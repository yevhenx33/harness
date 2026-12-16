from __future__ import annotations

import asyncio
import json
import os
import socket
import subprocess
import sys
import time
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from scripts import run_sync_assessment as assessment  # noqa: E402
from scripts.serve_sync_status import StatusState  # noqa: E402


def git(cwd: Path, *args: str) -> str:
    result = subprocess.run(
        ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
         "-c", "commit.gpgsign=false", *args],
        cwd=cwd, text=True, capture_output=True, check=True,
    )
    return result.stdout.strip()


class SyncAssessmentTest(unittest.TestCase):
    def setUp(self) -> None:
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def target(self, name: str, remote: str, branch: str) -> assessment.Target:
        checkout = self.root / name
        checkout.mkdir()
        origin = self.root / f"{name}.git"
        git(self.root, "init", "--bare", str(origin))
        git(checkout, "init", "-b", branch)
        git(checkout, "commit", "--allow-empty", "-m", name)
        git(checkout, "remote", "add", remote, str(origin))
        git(checkout, "push", remote, f"HEAD:refs/heads/{branch}")
        return assessment.Target(checkout, remote, branch)

    def advance_remote(self, target: assessment.Target, *, fetch: bool) -> str:
        peer = self.root / "peer"
        git(self.root, "clone", "--branch", target.branch, target.remote_url, str(peer))
        git(peer, "commit", "--allow-empty", "-m", "remote change")
        git(peer, "push", "origin", f"HEAD:{target.ref}")
        if fetch:
            git(target.root, "fetch", target.remote)
        return git(peer, "rev-parse", "HEAD")

    def test_two_independent_targets_and_ambient_git_redirection(self) -> None:
        a = self.target("a", "origin", "main")
        b = self.target("b", "upstream", "release/next")
        before = git(b.root, "rev-parse", "HEAD")
        remote = self.advance_remote(b, fetch=False)
        with patch("scripts.run_sync_assessment.codex_command") as codex, patch.dict(
            os.environ, GIT_DIR=str(a.root / ".git"), GIT_WORK_TREE=str(a.root)
        ):
            b = assessment.Target(b.root, b.remote, b.branch)
            first = assessment.assess(target=a)
            second = assessment.assess(target=b)
        codex.assert_not_called()
        self.assertEqual(first["host_state"], "up-to-date")
        self.assertEqual(first["target"], a.identity())
        self.assertEqual(second["status"], "inconclusive")
        self.assertEqual(second["live_remote"], remote)
        self.assertEqual(second["target"], b.identity())

        git(b.root, "fetch", b.remote)
        cli = subprocess.run(
            [sys.executable, "-B", str(ROOT / "scripts/run_sync_assessment.py"),
             "--root", str(b.root), "--remote", b.remote, "--branch", b.branch],
            cwd=a.root, text=True, capture_output=True, check=True,
        )
        result = json.loads(cli.stdout)
        self.assertEqual(result["host_state"], "fast-forward-available")
        self.assertEqual(result["decision_owner"], "host")
        self.assertEqual(result["receipt"]["target"], b.identity())
        self.assertEqual(result["receipt"]["local_commit"], before)
        self.assertEqual(result["receipt"]["remote_commit"], remote)
        self.assertEqual(git(b.root, "rev-parse", "HEAD"), before)
        self.assertEqual(git(b.root, "status", "--porcelain"), "")
        git(b.root, "remote", "set-url", b.remote, a.remote_url)
        with self.assertRaisesRegex(RuntimeError, "configured remote changed"):
            assessment.assess(target=b)

    def test_opt_in_receipt_requires_same_target_even_for_matching_commits(self) -> None:
        a = self.target("a", "origin", "main")
        b = self.target("b", "upstream", "release/next")
        git(b.root, "commit", "--allow-empty", "-m", "local change")
        remote = self.advance_remote(b, fetch=True)
        local = git(b.root, "rev-parse", "HEAD")
        real_run = assessment.run
        receipt_target = a.identity()
        requests = []

        def run(target, command, timeout=30, input_text=None):
            if command[0] != "fake-codex":
                return real_run(target, command, timeout, input_text)
            self.assertEqual(target, b)
            self.assertLess(command.index("--sandbox"), command.index("exec"))
            self.assertLess(command.index("--ask-for-approval"), command.index("exec"))
            self.assertIn("--ignore-user-config", command)
            self.assertEqual(command[command.index("-C") + 1], str(b.root))
            contract = json.loads(input_text[input_text.index("{"):])
            self.assertEqual(contract["target"], b.identity())
            self.assertEqual(contract["local_ref"], b.ref)
            self.assertEqual(contract["tracking_ref"], b.tracking_ref)
            requests.append(contract)
            receipt = {
                "task_id": "harness-sync-assessment-v2", "target": receipt_target,
                "local_commit": local, "remote_commit": remote, "sync_state": "diverged",
                "evidence": ["fixture"], "risk": "fixture", "next": "review",
            }
            stream = json.dumps({
                "type": "item.completed", "item": {"type": "agent_message", "text": json.dumps(receipt)}
            })
            return subprocess.CompletedProcess(command, 0, stream, "")

        with patch("scripts.run_sync_assessment.run", side_effect=run):
            self.assertEqual(assessment.assess(target=b)["decision_owner"], "host")
            self.assertEqual(requests, [])
            with self.assertRaisesRegex(RuntimeError, "oracle disagreement"):
                assessment.assess(codex="fake-codex", target=b)
            receipt_target = b.identity()
            result = assessment.assess(codex="fake-codex", target=b)
            self.assertEqual(result["decision_owner"], "codex")
            self.assertEqual(result["receipt"]["target"], b.identity())
        self.assertEqual(len(requests), 2)

    def test_dirty_checked_out_target_and_wrong_branch(self) -> None:
        target = self.target("one", "origin", "main")
        (target.root / "pending").write_text("dirty")
        with patch("scripts.run_sync_assessment.codex_command") as codex:
            self.assertEqual(assessment.assess(codex="fake", target=target)["host_state"], "dirty")
            git(target.root, "switch", "-c", "unrelated")
            self.assertEqual(assessment.assess(codex="fake", target=target)["host_state"], "inconclusive")
        codex.assert_not_called()

    def test_status_socket_clients(self) -> None:
        def rust_client() -> None:
            binary = self.root / "sync-server"
            subprocess.run(["rustc", "--edition=2021", "scripts/serve_sync_status.rs", "-o", binary],
                           cwd=ROOT, check=True, timeout=60)
            self.exercise_socket("rust", [binary])

        # Each adapter owns its checkout, remote and socket. Overlap the single
        # compile with Python, and report both outcomes on the unittest thread.
        with ThreadPoolExecutor(max_workers=2) as pool:
            rust = pool.submit(rust_client)
            python = pool.submit(self.exercise_socket, "python",
                                 [sys.executable, "-B", "scripts/serve_sync_status.py"])
            for adapter, result in (("python", python), ("rust", rust)):
                with self.subTest(adapter=adapter):
                    result.result()

    def exercise_socket(self, adapter, command) -> None:
        target = self.target(adapter, "upstream", "release/next")
        head = git(target.root, "rev-parse", "HEAD")
        path = self.root / f"{adapter}.sock"
        remote = Path(target.remote_url)
        offline = remote.with_suffix(".offline")
        remote.rename(offline)
        server = subprocess.Popen([
            *command, "--socket", path, "--interval", "0.1", "--timeout", "3",
            "--root", target.root, "--remote", target.remote, "--branch", target.branch,
        ], cwd=ROOT)

        def observe(expected):
            deadline = time.monotonic() + 8
            latest = None
            while time.monotonic() < deadline:
                self.assertIsNone(server.poll(), "adapter exited before serving client")
                time.sleep(0.05)
                with socket.socket(socket.AF_UNIX) as client:
                    client.settimeout(2)
                    try:
                        client.connect(str(path))
                    except (FileNotFoundError, ConnectionRefusedError):
                        continue
                    with client.makefile("rb") as stream:
                        frame = stream.readline()
                        self.assertTrue(frame.endswith(b"\n"))
                        latest = json.loads(frame)
                        if adapter == "python":
                            self.assertEqual(stream.read(1), b"")
                        else:
                            client.sendall(b"next\n")
                            followup = json.loads(stream.readline())
                            self.assertGreaterEqual(followup["sequence"], latest["sequence"])
                            latest = followup
                if latest["service_state"] == expected:
                    return latest
            self.fail(f"expected {expected}, last response {latest}")

        try:
            failed = observe("error")
            self.assertEqual(path.stat().st_mode & 0o777, 0o600)
            self.assertTrue(failed["error"])
            self.assertEqual(failed["sequence"], 0)
            for field in ("result", "verified_at_unix_ms", "age_ms"):
                self.assertIsNone(failed[field])
            offline.rename(remote)
            first = observe("ready")
            self.assertGreater(first["sequence"], 0)
            self.assertGreater(first["verified_at_unix_ms"], 0)
            self.assertEqual(first["result"]["host_state"], "up-to-date")
            self.assertEqual(first["result"]["target"], target.identity())
            self.assertEqual(first["result"]["live_remote"], head)
            remote.rename(offline)
            stale = observe("stale")
            self.assertTrue(stale["error"])
            self.assertGreaterEqual(stale["age_ms"], 0)
            self.assertEqual(stale["result"], first["result"])
            self.assertGreaterEqual(stale["sequence"], first["sequence"])
            if stale["sequence"] == first["sequence"]:
                self.assertEqual(stale["verified_at_unix_ms"], first["verified_at_unix_ms"])
                self.assertGreaterEqual(stale["age_ms"], first["age_ms"])
            (target.root / "pending").write_text("fixture")
            offline.rename(remote)
            recovered = observe("ready")
            self.assertIsNone(recovered["error"])
            self.assertGreater(recovered["sequence"], stale["sequence"])
            self.assertEqual(recovered["result"]["host_state"], "dirty")
            self.assertEqual(git(target.root, "rev-parse", "HEAD"), head)
            self.assertEqual(git(target.root, "status", "--porcelain"), "?? pending")
            schema = json.loads(assessment.SCHEMA.read_text())
            contract = json.loads(assessment.CONTRACT.read_text())
            self.assertEqual(set(schema["properties"]["sync_state"]["enum"]), set(contract["states"]))
            self.assertEqual(schema["properties"]["task_id"]["const"], contract["task_id"])
            for view in (first, stale, recovered):
                self.assertIsInstance(view["refreshing"], bool)
                result = view["result"]
                self.assertIs(result["repository_unchanged"], True)
                self.assertEqual(result["status"], "verified win")
                receipt = result["receipt"]
                self.assertEqual(set(receipt), set(schema["required"]))
                self.assertEqual(receipt["task_id"], contract["task_id"])
                self.assertEqual(receipt["target"], target.identity())
                self.assertEqual(receipt["local_commit"], head)
                self.assertEqual(receipt["remote_commit"], head)
                self.assertEqual(receipt["sync_state"], result["host_state"])
        finally:
            server.terminate()
            try:
                server.wait(timeout=5)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
                raise

    def test_memory_state_preserves_last_result_on_refresh_failure(self) -> None:
        target = self.target("one", "origin", "main")
        state = StatusState(target)
        result = assessment.assess(target=target)
        with patch("scripts.serve_sync_status.assessment.assess", return_value=result) as assess:
            asyncio.run(state.refresh(1))
            assess.assert_called_once_with(1, target=target)
        original = state.view()
        self.assertEqual(original["service_state"], "ready")
        with patch("scripts.serve_sync_status.assessment.assess", side_effect=RuntimeError("offline")):
            asyncio.run(state.refresh(1))
        view = state.view()
        self.assertEqual(view["service_state"], "stale")
        self.assertEqual(view["verified_at_unix_ms"], original["verified_at_unix_ms"])
        self.assertEqual(view["sequence"], 1)
        self.assertEqual(view["result"], result)
        self.assertEqual(view["error"], "offline")
        asyncio.run(state.refresh(2))
        self.assertEqual(state.view()["service_state"], "ready")
        self.assertEqual(state.sequence, 2)
        self.assertIsNone(state.error)
        state.completed -= 126
        self.assertEqual(state.view()["service_state"], "stale")
        self.assertGreaterEqual(state.view()["age_ms"], 126000)

    def test_invalid_and_late_results_do_not_advance(self) -> None:
        target = self.target("one", "origin", "main")
        state = StatusState(target)
        self.assertEqual(state.view()["service_state"], "verifying")
        result = assessment.assess(target=target)
        for change in ({"status": "inconclusive"}, {"host_state": "unknown"},
                       {"target": {}}, {"repository_unchanged": False}):
            with patch.object(assessment, "assess", return_value=result | change):
                asyncio.run(state.refresh(1))
            self.assertEqual(state.view()["service_state"], "error")
            self.assertIsNone(state.view()["age_ms"])

        def delayed(*args, **kwargs):
            time.sleep(0.05)
            return result

        with patch.object(assessment, "assess", side_effect=delayed):
            asyncio.run(state.refresh(0.01))
        self.assertIn("timed out", state.error)
        self.assertEqual(state.sequence, 0)
        self.assertIsNone(state.result)
        asyncio.run(state.refresh(2))
        self.assertEqual(state.sequence, 1)


if __name__ == "__main__":
    unittest.main()
