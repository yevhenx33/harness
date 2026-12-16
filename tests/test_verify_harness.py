from __future__ import annotations

import contextlib
import io
import fcntl
import os
import tempfile
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from scripts import verify_harness as verifier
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
        commands = dict(inventory)

        def outcome(command, *_):
            if command == commands["rust-build"]:
                raise subprocess.TimeoutExpired(command, 300)
            if command == commands["rust-test-build"]:
                raise FileNotFoundError("missing executable")
            return 2 if command == commands["skill-discovery-tests"] else 0

        with (
            patch.object(verifier, "execute", side_effect=outcome) as run,
            contextlib.redirect_stderr(io.StringIO()) as stderr,
        ):
            failures = run_checks(inventory)
        self.assertEqual(failures, ["rust-build", "release-boundary", "activation-source",
                                    "rust-test-build", "release-activation-tests", "skill-discovery-tests"])
        self.assertIn("blocked by rust-build", stderr.getvalue())
        called = [call.args[0] for call in run.call_args_list]
        self.assertCountEqual(called, [cmd for name, cmd in inventory if name not in
                                      {"release-boundary", "activation-source", "release-activation-tests"}])
        self.assertEqual(verifier.CHECK_TIMEOUT_SECONDS, 300)

    def test_disposable_cargo_builds_respect_diagnostic_overrides(self) -> None:
        inventory = checks(Path("/external/build"))
        for overrides in ({}, {"CARGO_PROFILE_TEST_DEBUG": "2", "CARGO_PROFILE_TEST_INCREMENTAL": "true"}):
            with (
                self.subTest(overrides=overrides),
                patch.dict(os.environ, dict(overrides, HARNESS_CATALOG_BIN="stale",
                                            HARNESS_SYNC_SERVER_BIN="stale", CARGO_TARGET_DIR="stale"), clear=True),
                patch.object(verifier, "execute", return_value=0) as run,
                contextlib.redirect_stderr(io.StringIO()),
            ):
                self.assertEqual(run_checks(inventory), [])
                for call in run.call_args_list:
                    expected = {"PYTHONDONTWRITEBYTECODE": "1", **overrides}
                    if call.args[0][0] == "cargo":
                        expected["CARGO_TARGET_DIR"] = "/external/build/cargo"
                        if not overrides:
                            expected.update(CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_TEST_INCREMENTAL="false")
                    self.assertEqual(call.args[1], expected)

    def test_failed_gate_fails_verification(self) -> None:
        with (
            patch.dict(os.environ, HARNESS_VERIFY_CACHE="off"),
            patch.object(verifier, "run_checks", return_value=["sync-status-tests"]),
            contextlib.redirect_stderr(io.StringIO()) as stderr,
        ):
            self.assertEqual(main(), 1)
        self.assertIn("sync-status-tests", stderr.getvalue())

    def test_success_reports_executed_count(self) -> None:
        with (
            patch.dict(os.environ, HARNESS_VERIFY_CACHE="off"),
            patch.object(verifier, "execute", return_value=0) as run,
            contextlib.redirect_stdout(io.StringIO()) as stdout,
            contextlib.redirect_stderr(io.StringIO()),
        ):
            self.assertEqual(main(), 0)
        self.assertIn(f"({run.call_count} checks)", stdout.getvalue())


    def test_failed_output_capture_keeps_next_package_runnable(self):
        packages = tuple(gate for gate in checks(Path("/external/build")) if gate[1][0] == "cargo")
        with (
            patch.object(verifier, "TemporaryFile", side_effect=[
                OSError("no space"), io.BytesIO(), io.BytesIO()]),
            patch.object(verifier, "execute", return_value=0) as run,
            contextlib.redirect_stderr(io.StringIO()),
        ):
            self.assertEqual(run_checks(packages), ["skill-discovery-tests"])
            self.assertEqual(run.call_args.args[0], packages[1][1])

    def test_timeout_blocks_stale_binary_but_runs_independent_gate(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            result = Path(directory) / "result"
            stale = Path(directory) / "stale"
            stale.write_text(f"#!/bin/sh\ntouch {result}\n")
            stale.chmod(0o700)
            inventory = (
                ("rust-build", (sys.executable, "-c", "import time; time.sleep(2)")),
                ("activation-source", (str(stale),)),
                ("other", ("touch", str(result.with_suffix(".other")))),
            )
            with (
                patch.object(verifier, "CHECK_TIMEOUT_SECONDS", 0.2),
                contextlib.redirect_stderr(io.StringIO()) as stderr,
            ):
                self.assertEqual(run_checks(inventory), ["rust-build", "activation-source"])
            self.assertIn("timed out", stderr.getvalue())
            self.assertFalse(result.exists())
            self.assertTrue(result.with_suffix(".other").exists())


class CargoReuseTest(unittest.TestCase):
    def setUp(self):
        self.cache = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.build = self.cache / "fresh"
        self.inputs = (b"a" * 32, b"b" * 64, b"c" * 32)
        self.keys = self.enterContext(patch.object(verifier, "build_inputs", return_value=self.inputs))
        self.output = self.enterContext(contextlib.redirect_stdout(io.StringIO()))
        self.log = self.enterContext(contextlib.redirect_stderr(io.StringIO()))
        self.enterContext(patch.dict(os.environ, HARNESS_VERIFY_CACHE=str(self.cache)))

    def test_prepare_only_compiles_and_full_run_still_executes_every_gate(self):
        with patch.object(verifier, "execute", return_value=0) as run:
            self.assertEqual(main(prepare=True), 0)
            commands = [call.args[0] for call in run.call_args_list]
            self.assertEqual(len(commands), 2)
            for cmd in commands:
                self.assertEqual(cmd[:2], ("cargo", "test"))
                self.assertIn("--no-run", cmd)
                self.assertIn("--locked", cmd)
            self.assertNotIn("harness-verification: ok", self.output.getvalue())
            run.reset_mock()
            self.assertEqual(main(), 0)
            self.assertEqual(run.call_count, 11)
            self.assertTrue(all("--no-run" not in call.args[0] for call in run.call_args_list))

    def test_content_change_even_when_mtime_is_preserved(self):
        source = self.cache / "source.rs"
        source.write_bytes(b"before")
        stamp = source.stat().st_mtime_ns
        digest = verifier.fingerprint([source])
        source.write_bytes(b"after!")
        os.utime(source, ns=(stamp, stamp))
        self.assertNotEqual(digest, verifier.fingerprint([source]))
        with patch.object(verifier, "execute", return_value=0):
            self.assertEqual(main(prepare=True), 0)
            self.keys.return_value = (self.inputs[0], b"x" * 64, self.inputs[2])
            with patch.object(subprocess, "run") as clean:
                self.assertEqual(main(prepare=True), 0)
                self.assertEqual(clean.call_count, 1)
                self.assertIn("harness-skill-discovery", clean.call_args.args[0])

    def test_prepare_refreshes_products_rebuilt_by_cargo_after_restore(self):
        observed = []

        def recompile(build, target, prepare):
            product = target / "product"
            observed.append(product.read_bytes() if product.exists() else None)
            if prepare:
                product.write_bytes(b"new" if product.exists() else b"old")
            return []

        with patch.object(verifier, "cargo_checks", side_effect=recompile):
            self.assertEqual(main(prepare=True), 0)
            self.assertEqual(main(prepare=True), 0)
            self.assertEqual(verifier.verify_cargo(self.build, self.cache, False), [])
        self.assertEqual(observed, [None, b"old", b"new"])

    def test_orphan_seal_and_inventory_limit(self):
        seal = self.cache / "harness-seal-v1"
        seal.write_bytes(b"unrelated")
        self.assertEqual(main(prepare=True), 1)
        self.assertEqual(seal.read_bytes(), b"unrelated")
        (self.cache / "directory").mkdir()
        with patch.object(verifier, "MAX_ENTRIES", 1), self.assertRaises(ValueError):
            verifier.files_under(self.cache)

    def test_corruption_missing_output_and_toolchain_change_force_fresh_target(self):
        observed = []

        def compile_pair(build, target, prepare):
            observed.append((target / "prior").exists())
            (target / "prior").touch()
            (target / "product").write_bytes(b"valid")
            return []

        with patch.object(verifier, "cargo_checks", side_effect=compile_pair):
            self.assertEqual(main(prepare=True), 0)
            product = self.cache / "harness-target-v1" / "product"
            self.assertEqual(main(prepare=True), 0)
            product.write_bytes(b"other")
            self.assertEqual(main(prepare=True), 0)
            product.unlink()
            self.assertEqual(main(prepare=True), 0)
            self.keys.return_value = (b"z" * 32, *self.inputs[1:])
            self.assertEqual(main(prepare=True), 0)
        self.assertEqual(observed, [False, True, False, False, False])

    def test_lock_contention_and_unowned_cache_never_consume_or_remove_old_files(self):
        target = self.cache / "harness-target-v1"
        target.mkdir()
        private = target / "unrelated"
        private.write_text("preserve")
        (self.cache / "harness-seal-v1").write_bytes(b"bad")
        with patch.object(verifier, "cargo_checks", return_value=[]) as run:
            lock = os.open(self.cache, os.O_DIRECTORY)
            try:
                fcntl.flock(lock, fcntl.LOCK_EX)
                self.assertEqual(verifier.verify_cargo(self.build, self.cache, False), [])
                run.assert_called_once_with(self.build, None, False)
                self.keys.assert_not_called()
            finally:
                os.close(lock)
            self.assertEqual(main(prepare=True), 1)
            self.assertEqual(private.read_text(), "preserve")
            self.assertEqual(run.call_count, 1)

    def test_drift_and_oversized_build_do_not_leave_reusable_outputs(self):
        def oversized(build, target, prepare):
            (target / "large").write_bytes(b"x" * 512)
            return []

        with patch.object(verifier, "cargo_checks", side_effect=oversized):
            with patch.object(verifier, "MAX_TARGET_BYTES", 256):
                self.assertEqual(main(prepare=True), 1)
            self.assertFalse(any(self.cache.rglob("large")))
            self.keys.side_effect = [self.inputs, (b"z" * 32, *self.inputs[1:])]
            self.assertEqual(main(prepare=True), 1)
            self.assertFalse(any(self.cache.rglob("large")))


if __name__ == "__main__":
    unittest.main()
