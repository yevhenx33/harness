"""Exercise the canonical scheduler in isolated miniature test trees."""

from pathlib import Path
import subprocess
import sys
import tempfile
import textwrap
import unittest


RUNNER = Path(__file__).resolve().parents[1] / "scripts/run_python_tests.py"


class PythonRunnerTest(unittest.TestCase):
    def run_tree(self, files):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        tests = root / "tests"
        tests.mkdir()
        (root / "repo_fixture.py").write_text("value = 42")
        for name, body in files.items():
            path = tests / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(textwrap.dedent(body))
        return subprocess.run([sys.executable, "-B", RUNNER], cwd=root,
                              capture_output=True, text=True, timeout=15)

    def test_future_modules_and_packages_run_once_with_fixtures(self):
        module = """
            import os, sys, unittest, repo_fixture
            assert repo_fixture.value == 42
            assert os.path.dirname(os.path.abspath(sys.argv[0])) not in sys.path
            def setUpModule():
                os.environ["CASE_PID"] = str(os.getpid())
            class Future(unittest.TestCase):
                def test_first(self):
                    self.assertEqual(os.environ.pop("CASE_PID"), str(os.getpid()))
                def test_second(self):
                    self.assertNotIn("CASE_PID", os.environ)
        """
        result = self.run_tree({"test_new.py": module, "nested/__init__.py": "",
                                "nested/test_other.py": module})
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ("test_new", "nested.test_other"):
            for method in ("test_first", "test_second"):
                label = f"{method} ({name}.Future.{method}) ... ok"
                self.assertEqual(result.stderr.count(label), 1, result.stderr)
        self.assertIn("Ran 4 tests", result.stderr)

    def test_broken_import_crash_and_blocked_fixture_do_not_hide_other_results(self):
        result = self.run_tree({
            "test_a.py": "raise ImportError('fixture import failed')",
            "test_b.py": """
                import os, unittest
                class Crashed(unittest.TestCase):
                    def test_crash(self):
                        os._exit(0)
            """,
            "test_c.py": """
                import unittest
                def setUpModule():
                    raise unittest.SkipTest("fixture unavailable")
                class Blocked(unittest.TestCase):
                    def test_missing(self):
                        pass
            """,
            "test_d.py": """
                import unittest
                class Independent(unittest.TestCase):
                    def test_failure(self):
                        self.fail("independent failure")
                    def test_success(self):
                        pass
            """,
        })
        self.assertNotEqual(result.returncode, 0)
        for detail in ("fixture import failed", "test_b: exit 0", "fixture unavailable",
                       "AssertionError: independent failure", "test_success) ... ok"):
            self.assertIn(detail, result.stderr)

    def test_assertion_failure_fails_even_with_full_count(self):
        result = self.run_tree({"test_only.py": """
            import unittest
            class Checks(unittest.TestCase):
                def test_failure(self):
                    self.fail("sole failure")
                def test_success(self):
                    pass
        """})
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("AssertionError: sole failure", result.stderr)
        self.assertIn("test_success (test_only.Checks.test_success) ... ok", result.stderr)
        self.assertIn("completed 2 of 2", result.stderr)
        self.assertIn("Ran 2 tests", result.stderr)
        self.assertTrue(result.stderr.rstrip().endswith("FAILED"), result.stderr)

    def test_empty_discovery_fails(self):
        result = self.run_tree({"test_empty.py": "# no test cases"})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("No Python tests discovered", result.stderr)
