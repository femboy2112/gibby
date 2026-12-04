import tempfile
import unittest
from pathlib import Path

from release import entry, inspect, next_version, order, parts, set_manifest_version, title, validate_notes

NOTES = """### Changes
Scoped fixture.
### Evidence
Synthetic evidence.
### Limitations
Not a real release.
### Installation and rollback
Not qualified.
"""


class ReleaseTests(unittest.TestCase):
    def test_names(self):
        self.assertEqual(title("0.0.1"), "Gibby v0.0.1 — S0 CH00 / Take 1: Please Stand By")
        self.assertEqual(title("0.3.2"), "Gibby v0.3.2 — S0 CH03 / Take 2: We Interrupt This Terminal")
        self.assertEqual(title("1.0.0"), "Gibby v1.0.0 — S1 CH00 / Take 0: This Is Not a Test")
        self.assertIn("Test Broadcast rc.2", title("0.9.1-rc.2"))
        self.assertIn("CH100", title("0.100.0"))

    def test_versions(self):
        self.assertEqual(next_version("0.0.0", "patch"), "0.0.1")
        self.assertEqual(next_version("0.1.9", "minor"), "0.2.0")
        self.assertLess(order("0.2.0-alpha.10"), order("0.2.0-rc.1"))
        self.assertLess(order("0.2.0-rc.1"), order("0.2.0"))
        for bad in ("0.01.0", "v0.1.0", "0.1.0+foo", "0.1.0-rc.0", "0.1.0\n"):
            with self.assertRaises(ValueError):
                parts(bad)
        with self.assertRaises(ValueError):
            next_version("0.2.0-rc.1", "patch")

    def test_manifest_scope(self):
        original = '[package]\nname = "gibby"\nversion = "0.0.0"\n[dependencies]\nversion = "99"\n'
        result = set_manifest_version(original, "0.0.1")
        self.assertIn('version = "0.0.1"', result)
        self.assertIn('version = "99"', result)

    def test_notes(self):
        self.assertEqual(validate_notes(NOTES), NOTES.strip())
        for bad in (NOTES.replace("### Evidence", "### Proof"),
                    NOTES.replace("Synthetic evidence.", ""),
                    NOTES + "\n## [999.0.0]"):
            with self.assertRaises(ValueError):
                validate_notes(bad)

    def make_fixture(self, root, version, approved=False):
        (root / "release").mkdir(exist_ok=True)
        (root / "Cargo.toml").write_text(f'[package]\nname="gibby"\nversion="{version}"\n')
        (root / "Cargo.lock").write_text(f'[[package]]\nname="gibby"\nversion="{version}"\n')
        (root / "CHANGELOG.md").write_text("# Changelog\n\n" + entry(version, NOTES))
        (root / "release/policy.toml").write_text(
            f'distribution_approved={str(approved).lower()}\nowner_license_decision="fixture"\n'
        )

    def test_distribution_and_stable_hold(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.make_fixture(root, "0.0.0")
            self.assertEqual(inspect(root)["candidate"], "false")
            self.make_fixture(root, "0.0.1")
            self.assertEqual(inspect(root)["eligible"], "false")
            self.make_fixture(root, "0.0.1", True)
            with self.assertRaises(ValueError):
                inspect(root)
            (root / "LICENSE").write_text("Fixture")
            (root / "THIRD-PARTY-NOTICES.md").write_text("Fixture")
            self.assertEqual(inspect(root)["eligible"], "true")
            self.make_fixture(root, "1.0.0", True)
            self.assertEqual(inspect(root)["eligible"], "false")

    def test_lock_and_changelog_fail_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.make_fixture(root, "0.0.1")
            (root / "Cargo.lock").unlink()
            with self.assertRaises(ValueError):
                inspect(root)
            self.make_fixture(root, "0.0.1")
            (root / "CHANGELOG.md").write_text("# Missing")
            with self.assertRaises(ValueError):
                inspect(root)


if __name__ == "__main__":
    unittest.main()
