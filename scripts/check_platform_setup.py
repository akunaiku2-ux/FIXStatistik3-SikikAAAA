#!/usr/bin/env python3
"""Check repository contribution files introduced by PLATFORM P-003."""

from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parent.parent
AUDITED_COMMIT = "f28c36921b7e8d1482f964306ce596e7a404baa2"


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


class PlatformSetupTests(unittest.TestCase):
    def test_existing_license_is_preserved(self):
        original = subprocess.check_output(
            ["git", "show", f"{AUDITED_COMMIT}:LICENSE"], cwd=ROOT
        )
        self.assertEqual((ROOT / "LICENSE").read_bytes(), original)

    def test_templates_request_task_evidence_and_risk(self):
        for path in (".github/ISSUE_TEMPLATE/task.md", ".github/pull_request_template.md"):
            with self.subTest(path=path):
                content = read(path).lower()
                for phrase in ("task id", "evidence", "risk"):
                    self.assertIn(phrase, content)

    def test_gitignore_covers_build_and_signing_outputs(self):
        entries = set(read(".gitignore").splitlines())
        self.assertTrue({"target/", "build/", ".gradle/", "*.so", "*.apk", "*.jks", "*.keystore", ".idea/"} <= entries)

    def test_root_documents_and_license_decision_exist(self):
        for path in ("CONTRIBUTING.md", "SECURITY.md", "docs/adr/PLATFORM-0002-existing-license.md"):
            with self.subTest(path=path):
                self.assertTrue(read(path).strip())

    def test_editorconfig_is_root_and_uses_utf8(self):
        content = read(".editorconfig")
        self.assertIn("root = true", content)
        self.assertIn("charset = utf-8", content)


if __name__ == "__main__":
    unittest.main(verbosity=2)
