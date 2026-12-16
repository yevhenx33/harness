from __future__ import annotations

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from scripts.verify_policy import verify  # noqa: E402


class RepositoryPolicyTest(unittest.TestCase):
    def test_real_repository_is_valid(self) -> None:
        self.assertEqual(verify(ROOT), [])


class PolicyIntegrityTest(unittest.TestCase):
    def setUp(self) -> None:
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.versions = self.root / "agents" / "versions"
        self.versions.mkdir(parents=True)
        self.index = self.versions.parent / "README.md"
        self.policy = self.root / "AGENTS.md"
        current = b"[index](agents/README.md)\n"
        self.policy.write_bytes(current)
        lines = []
        for version, status, content in (
            ("v001", "Superseded", b"first\n"),
            ("v002", "Current", current),
        ):
            (self.versions / f"{version}.md").write_bytes(content)
            lines.append(f"| [`{version}`](versions/{version}.md) | {status} |")
            lines.append(f"{version} {hashlib.sha256(content).hexdigest()}")
        self.index.write_text("\n".join(lines))
        self.assertEqual(verify(self.root), [])

    def errors(self) -> str:
        return "\n".join(verify(self.root))

    def test_rejects_root_snapshot_mismatch(self) -> None:
        self.policy.write_text("changed")
        self.assertIn("does not match current snapshot", self.errors())

    def test_rejects_wrong_hash(self) -> None:
        (self.versions / "v001.md").write_text("changed")
        self.assertIn("hash mismatch for v001", self.errors())

    def test_rejects_missing_sequence_number(self) -> None:
        (self.versions / "v001.md").unlink()
        self.assertIn("versions are not sequential", self.errors())

    def test_rejects_duplicate_current_version(self) -> None:
        self.index.write_text(self.index.read_text().replace("Superseded", "Current"))
        self.assertIn("expected exactly one current policy version", self.errors())

    def test_rejects_broken_local_link(self) -> None:
        (self.root / "README.md").write_text("[missing](docs/missing.md)")
        self.assertIn("broken local link", self.errors())


if __name__ == "__main__":
    unittest.main()
