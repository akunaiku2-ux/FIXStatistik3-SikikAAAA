"""Tests for Conventional Commit pull request titles."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from check_pr_title import valid_agent_title, valid_title


class PullRequestTitleTests(unittest.TestCase):
    def test_conventional_titles(self):
        for title in ("feat: add export", "fix(core): handle missing value", "refactor(api)!: change interface"):
            with self.subTest(title=title):
                self.assertTrue(valid_title(title))

    def test_bad_titles(self):
        for title in ("Fix stuff", "fix:", "fix: ", "fix : broken", "fix: first\nsecond"):
            with self.subTest(title=title):
                self.assertFalse(valid_title(title))

    def test_agent_titles_obey_type_scope_and_subject(self):
        self.assertTrue(valid_agent_title("fix(core/ols): handle input", "core"))
        self.assertTrue(valid_agent_title("ci(platform): add checks", "platform"))
        self.assertFalse(valid_agent_title("update(core): handle input", "core"))
        self.assertFalse(valid_agent_title("fix(app): handle input", "core"))
        self.assertFalse(valid_agent_title("fix: handle input", "core"))
        self.assertFalse(valid_agent_title("fix(core): Handle input", "core"))
        self.assertFalse(valid_agent_title("fix(core): handle input.", "core"))
