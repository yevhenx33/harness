from __future__ import annotations

import contextlib
import io
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from scripts.verify_harness import checks, main, run_checks  # noqa: E402


class HarnessVerificationTest(unittest.TestCase):
    def test_inventory_preserves_required_gates(self) -> None:
        build = Path("/external/build")
        with patch.dict("os.environ", HARNESS_RELEASE_BASE="baseline"):
            inventory = checks(build)
        commands = dict(inventory)
        self.assertEqual(len(commands), len(inventory))
        self.assertEqual(list(commands), [
            "rust-build", "release-boundary", "activation-source",
            "rust-test-build", "release-activation-tests",
            "sync-test-build", "sync-status-tests",
            "skill-discovery-tests", "harness-evidence-tests",
            "policy-integrity", "tests",
        ])
        self.assertEqual(commands["release-boundary"][1:], ("release", str(ROOT), "baseline"))
        self.assertEqual(commands["activation-source"][1:], ("skills", str(ROOT)))
        for compile_step, run_step, source in (
            ("rust-test-build", "release-activation-tests", "tests/release_activation.rs"),
            ("sync-test-build", "sync-status-tests", "scripts/serve_sync_status.rs"),
        ):
            command = commands[compile_step]
            self.assertIn("--test", command)
            self.assertIn(source, command)
            self.assertEqual(commands[run_step], (command[command.index("-o") + 1],))
        for gate, package in (
            ("skill-discovery-tests", "harness-skill-discovery"),
            ("harness-evidence-tests", "harness-evidence"),
        ):
            command = commands[gate]
            self.assertEqual(command[:2], ("cargo", "test"))
            self.assertIn("--locked", command)
            self.assertEqual(command[command.index("-p") + 1], package)
            self.assertEqual(command[command.index("--target-dir") + 1], str(build / "cargo"))

    def test_failures_and_timeouts_do_not_skip_later_checks(self) -> None:
        inventory = checks(Path("/external/build"))
        outcomes = [
            subprocess.TimeoutExpired([], 300),
            FileNotFoundError("missing executable"),
            subprocess.CompletedProcess([], 2),
        ]
        outcomes.extend([subprocess.CompletedProcess([], 0)] * (len(inventory) - len(outcomes)))
        with (
            patch("scripts.verify_harness.subprocess.run", side_effect=outcomes) as run,
            contextlib.redirect_stderr(io.StringIO()) as stderr,
        ):
            self.assertEqual(run_checks(inventory), ["rust-build", "release-boundary", "activation-source"])
        self.assertIn("rust-build: failed", stderr.getvalue())
        self.assertEqual([call.args[0] for call in run.call_args_list], [cmd for _, cmd in inventory])
        for call in run.call_args_list:
            self.assertEqual(call.kwargs["timeout"], 300)

    def test_disposable_cargo_builds_respect_diagnostic_overrides(self) -> None:
        inventory = checks(Path("/external/build"))
        for overrides in ({}, {"CARGO_PROFILE_TEST_DEBUG": "2", "CARGO_PROFILE_TEST_INCREMENTAL": "true"}):
            with (
                self.subTest(overrides=overrides),
                patch.dict("os.environ", overrides, clear=True),
                patch("scripts.verify_harness.subprocess.run", return_value=subprocess.CompletedProcess([], 0)) as run,
            ):
                self.assertEqual(run_checks(inventory), [])
                for call in run.call_args_list:
                    env = call.kwargs["env"]
                    expected = {"PYTHONDONTWRITEBYTECODE": "1", **overrides}
                    if call.args[0][0] == "cargo" and not overrides:
                        expected.update(CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_TEST_INCREMENTAL="false")
                    self.assertEqual(env, expected)

    def test_failed_gate_fails_verification(self) -> None:
        with (
            patch("scripts.verify_harness.run_checks", return_value=["sync-status-tests"]),
            contextlib.redirect_stderr(io.StringIO()) as stderr,
        ):
            self.assertEqual(main(), 1)
        self.assertIn("sync-status-tests", stderr.getvalue())

    def test_success_reports_executed_count(self) -> None:
        with (
            patch("scripts.verify_harness.subprocess.run", return_value=subprocess.CompletedProcess([], 0)) as run,
            contextlib.redirect_stdout(io.StringIO()) as stdout,
        ):
            self.assertEqual(main(), 0)
        self.assertIn(f"({run.call_count} checks)", stdout.getvalue())


if __name__ == "__main__":
    unittest.main()
