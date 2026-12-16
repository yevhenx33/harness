#!/usr/bin/env python3
"""Serve the latest verified harness state from memory over a Unix socket."""

import argparse
import asyncio
import contextlib
import json
import os
import time
from pathlib import Path

if __package__:
    from scripts import run_sync_assessment as assessment
else:
    import run_sync_assessment as assessment


CONCLUSIVE_STATES = tuple(
    state for state in json.loads(assessment.CONTRACT.read_text(encoding="utf-8"))["states"]
    if state != "inconclusive"
)


class StatusState:
    def __init__(self, target: assessment.Target, max_age: float = 125) -> None:
        self.target = target
        self.max_age = max_age
        self.completed = 0.0
        self.result = None
        self.error = None
        self.refreshed_at = 0.0
        self.refreshing = False
        self.sequence = 0

    def view(self) -> dict[str, object]:
        verified = self.result is not None
        age = time.monotonic() - self.completed
        if verified:
            state = "stale" if self.error is not None or age >= self.max_age else "ready"
        else:
            state = "error" if self.error is not None else "verifying"
        return {
            "service_state": state,
            "sequence": self.sequence,
            "verified_at_unix_ms": round(self.refreshed_at * 1000) if verified else None,
            "age_ms": round(age * 1000) if verified else None,
            "refreshing": self.refreshing,
            "result": self.result,
            "error": self.error,
        }

    async def refresh(self, timeout: int) -> None:
        if self.refreshing:
            return
        self.refreshing = True
        try:
            # A timed-out thread cannot be killed. Drain it before another attempt.
            worker = asyncio.create_task(asyncio.to_thread(assessment.assess, timeout, target=self.target))
            done, _ = await asyncio.wait({worker}, timeout=timeout)
            if not done:
                self.error = "sync assessment timed out"
                await asyncio.gather(worker, return_exceptions=True)
                return
            result = worker.result()
            if (result.get("status") != "verified win" or result.get("target") != self.target.identity()
                    or result.get("repository_unchanged") is not True
                    or result.get("host_state") not in CONCLUSIVE_STATES):
                raise RuntimeError("sync assessment inconclusive")
            self.result = result
            self.error = None
            self.refreshed_at = time.time()
            self.completed = time.monotonic()
            self.sequence += 1
        except asyncio.CancelledError:
            self.error = "sync assessment cancelled"
            raise
        except Exception as error:  # preserve the last verified result
            self.error = str(error)[:512] or "sync assessment failed"
        finally:
            self.refreshing = False


async def respond(state: StatusState, _reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
    try:
        writer.write(json.dumps(state.view(), separators=(",", ":")).encode() + b"\n")
        await asyncio.wait_for(writer.drain(), 1)
    except (OSError, asyncio.TimeoutError):
        writer.transport.abort()
    finally:
        writer.close()


async def refresh_loop(state: StatusState, interval: float, timeout: int) -> None:
    while True:
        await state.refresh(timeout)
        await asyncio.sleep(interval)


async def serve(socket_path: Path, interval: float, timeout: int, target: assessment.Target) -> None:
    if not 0.1 <= interval <= 86400 or not 1 <= timeout <= 3600:
        raise ValueError("use interval 0.1..86400s and timeout of 1..3600s")
    if socket_path.exists():
        raise RuntimeError(f"socket already exists: {socket_path}")
    state = StatusState(target, interval + timeout)
    server = await asyncio.start_unix_server(lambda r, w: respond(state, r, w), path=socket_path)
    os.chmod(socket_path, 0o600)
    refresher = asyncio.create_task(refresh_loop(state, interval, timeout))
    try:
        async with server:
            await server.serve_forever()
    finally:
        refresher.cancel()
        with contextlib.suppress(asyncio.CancelledError):
            await refresher
        socket_path.unlink(missing_ok=True)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--socket", type=Path, default=Path(f"/tmp/harness-sync-status-{os.getuid()}.sock"))
    parser.add_argument("--interval", type=float, default=5.0)
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--remote", default="origin")
    parser.add_argument("--branch", default="main")
    parser.add_argument("--verify-policy", action="store_true")
    arguments = parser.parse_args()
    try:
        target = assessment.Target(arguments.root, arguments.remote, arguments.branch, arguments.verify_policy)
        asyncio.run(serve(arguments.socket, arguments.interval, arguments.timeout, target))
    except (KeyboardInterrupt, RuntimeError, OSError, ValueError) as error:
        if not isinstance(error, KeyboardInterrupt):
            print(json.dumps({"status": "blocked", "error": str(error)}))
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
