#!/usr/bin/env python3
"""Run the canonical Harness verification suite."""

from __future__ import annotations

import os
import subprocess
import sys
from tempfile import TemporaryDirectory
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
CHECK_TIMEOUT_SECONDS = 300


def checks(build: Path) -> tuple[tuple[str, tuple[str, ...]], ...]:
    guard = str(build / "guard")
    activation = str(build / "activation")
    sync = str(build / "sync")
    rust_test = ("rustc", "--edition=2021", "--test")
    cargo_test = ("cargo", "test", "--locked", "-j2", "--target-dir", str(build / "cargo"), "-p")
    base = os.environ.get("HARNESS_RELEASE_BASE", "main")
    return (
        ("rust-build", ("rustc", "--edition=2021", "scripts/verify_release.rs", "-o", guard)),
        ("release-boundary", (guard, "release", str(ROOT), base)),
        ("activation-source", (guard, "skills", str(ROOT))),
        ("rust-test-build", (*rust_test, "tests/release_activation.rs", "-o", activation)),
        ("release-activation-tests", (activation,)),
        ("sync-test-build", (*rust_test, "scripts/serve_sync_status.rs", "-o", sync)),
        ("sync-status-tests", (sync,)),
        ("skill-discovery-tests", (*cargo_test, "harness-skill-discovery")),
        ("harness-evidence-tests", (*cargo_test, "harness-evidence")),
        ("policy-integrity", (sys.executable, "scripts/verify_policy.py")),
        ("tests", (sys.executable, "-m", "unittest", "discover", "-s", "tests", "-v")),
    )


def run_checks(checks: tuple) -> list[str]:
    environment = os.environ | {"PYTHONDONTWRITEBYTECODE": "1"}
    # Cargo targets live for one verification only. Keep debug assertions and
    # overflow checks, but skip symbol data and incremental rebuild state.
    cargo_environment = environment.copy()
    cargo_environment.setdefault("CARGO_PROFILE_TEST_DEBUG", "0")
    cargo_environment.setdefault("CARGO_PROFILE_TEST_INCREMENTAL", "false")
    failures: list[str] = []
    for name, command in checks:
        try:
            result = subprocess.run(
                command,
                cwd=ROOT,
                env=cargo_environment if command[0] == "cargo" else environment,
                check=False,
                timeout=CHECK_TIMEOUT_SECONDS,
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            print(f"{name}: failed ({error})", file=sys.stderr)
            failures.append(name)
            continue
        if result.returncode:
            failures.append(name)
    return failures


def main() -> int:
    with TemporaryDirectory(prefix="harness-verification-") as build:
        inventory = checks(Path(build))
        failures = run_checks(inventory)
    if failures:
        print(f"harness-verification: failed ({', '.join(failures)})", file=sys.stderr)
        return 1
    print(f"harness-verification: ok ({len(inventory)} checks)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
