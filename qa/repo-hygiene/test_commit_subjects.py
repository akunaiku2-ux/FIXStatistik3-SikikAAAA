"""Tests for Conventional Commit subjects and explicit history exceptions."""

import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from check_commit_subjects import load_exceptions, subject_problem
from check_pr_title import valid_agent_title, valid_title


class CommitSubjectTests(unittest.TestCase):
    def test_allowed_types_and_scopes(self):
        for subject in (
            "feat(core/ols): add robust standard errors",
            "fix(app): handle missing label",
            "ci(platform/repo-quality): enforce clean changes",
            "docs(platform)!: revise required policy",
        ):
            with self.subTest(subject=subject):
                self.assertTrue(valid_title(subject))

    def test_rejects_unapproved_or_malformed_subjects(self):
        for subject in (
            "style(platform): format guard tests",
            "update(platform): add policy",
            "ci: add policy",
            "fix(platform): Uppercase subject",
            "docs(platform): end with period.",
            "docs(platform): trailing space ",
            "docs(platform): first line\nsecond line",
        ):
            with self.subTest(subject=subject):
                self.assertFalse(valid_title(subject))

    def test_agent_scope_matches_identity(self):
        self.assertTrue(valid_agent_title("ci(platform/guard): check files", "platform"))
        self.assertFalse(valid_agent_title("ci(app): check files", "platform"))

    def test_only_recorded_pre_policy_commits_are_exempt(self):
        exceptions = load_exceptions()
        self.assertEqual(len(exceptions), 6)
        for commit, entry in exceptions.items():
            with self.subTest(commit=commit):
                self.assertEqual(entry["issue"], 50)
                self.assertIsNone(
                    subject_problem(commit, entry["subject"], "platform", exceptions)
                )
                self.assertIsNotNone(
                    subject_problem(commit, entry["subject"], "core", exceptions)
                )
        self.assertIsNotNone(
            subject_problem(
                "f" * 40,
                "style(platform): format a new change",
                "platform",
                exceptions,
            )
        )

    def test_exception_requires_exact_historical_subject(self):
        exceptions = load_exceptions()
        commit = next(iter(exceptions))
        self.assertIsNotNone(
            subject_problem(commit, "ci(platform): forged subject", "platform", exceptions)
        )

    def test_exception_manifest_rejects_new_legacy_commits(self):
        source = Path(".github/commit-subject-exceptions.json")
        data = json.loads(source.read_text(encoding="utf-8"))
        data["exceptions"]["f" * 40] = {
            "subject": "style(platform): excuse a new commit",
            "issue": 50,
            "reason": "This must not expand the fixed legacy allow-list.",
        }
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "exceptions.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "only the six documented Issue #50"):
                load_exceptions(path)


if __name__ == "__main__":
    unittest.main(verbosity=2)
