"""Exercise the Rust inventory check through canonical unittest discovery."""
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class SkillCatalogTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        build = tempfile.TemporaryDirectory()
        cls.addClassCleanup(build.cleanup)
        cls.binary = Path(build.name) / 'catalog'
        subprocess.run(['rustc', '--edition=2021', 'scripts/skill_catalog.rs',
                        '-o', cls.binary], cwd=ROOT, check=True, timeout=60)

    def test_retained_inventory_and_stale_copy(self):
        subprocess.run([self.binary], cwd=ROOT, check=True, timeout=10)
        with tempfile.TemporaryDirectory() as directory:
            scratch = Path(directory)
            for name in ('contracts', 'skills'):
                (scratch / name).symlink_to(ROOT / name, target_is_directory=True)
            (scratch / 'docs').mkdir()
            (scratch / 'docs/skills.md').write_text('# Stale inventory')
            result = subprocess.run([self.binary], cwd=scratch, capture_output=True,
                                    text=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('stale docs/skills.md', result.stderr)

    def test_new_package_uses_registry_without_recompilation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'docs').mkdir()
            (root / 'contracts').mkdir()
            package = root / 'skills/new-method'
            package.mkdir(parents=True)
            (package / 'SKILL.md').write_text(
                '---\nname: new-method\ndescription: Check a new method.\n---\n')
            (root / 'contracts/skill-activation.txt').write_text('new-method\n')
            registry = root / 'contracts/skill-provenance.tsv'
            row = 'new-method\tharness\tfixture\n'
            heading = '# Category: New methods\n'
            registry.write_text(heading + row)
            subprocess.run([self.binary, '--write'], cwd=root, check=True, timeout=10)
            inventory = root / 'docs/skills.md'
            generated = inventory.read_text()
            self.assertIn('## New methods', generated)
            self.assertIn('[new-method](../skills/new-method/SKILL.md) | core |', generated)
            for invalid in (row, heading, heading + row + row, heading + row + heading):
                with self.subTest(invalid=invalid):
                    registry.write_text(invalid)
                    result = subprocess.run([self.binary, '--write'], cwd=root,
                                            capture_output=True, timeout=10)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertEqual(inventory.read_text(), generated)
