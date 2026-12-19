"""Tests for the Conventional Commit pull request title policy."""

import contextlib
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from check_pr_title import main, valid_agent_title, valid_title


class PullRequestTitleTests(unittest.TestCase):
    def test_conventional_titles(self):
        for title in (
            "feat(platform): add export",
            "fix(core): handle missing value",
            "refactor(core/api)!: change interface",
        ):
            with self.subTest(title=title):
                self.assertTrue(valid_title(title))

    def test_bad_titles(self):
        for title in (
            "Fix stuff",
            "fix:",
            "fix: add scope",
            "fix : broken",
            "fix(platform): Uppercase subject",
            "fix(platform): trailing period.",
            "fix(platform): first\nsecond",
        ):
            with self.subTest(title=title):
                self.assertFalse(valid_title(title))

    def test_agent_titles_obey_type_scope_and_subject(self):
        self.assertTrue(valid_agent_title("fix(core/ols): handle input", "core"))
        self.assertTrue(valid_agent_title("ci(platform): add checks", "platform"))
        self.assertFalse(valid_agent_title("update(core): handle input", "core"))
        self.assertFalse(valid_agent_title("fix(app): handle input", "core"))
        self.assertFalse(valid_agent_title("fix(platform): Handle input", "platform"))
        self.assertFalse(valid_agent_title("fix(platform): handle input.", "platform"))

    def test_event_enforces_registered_agent_scope(self):
        event = {
            "pull_request": {
                "head": {"ref": "agent-core/ols"},
                "title": "fix(app): handle input",
            },
        }
        with tempfile.TemporaryDirectory() as directory:
            event_path = Path(directory) / "event.json"
            event_path.write_text(json.dumps(event), encoding="utf-8")
            with patch.dict(os.environ, {"GITHUB_EVENT_PATH": str(event_path)}):
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(main(), 1)
                    event["pull_request"]["title"] = "fix(core/ols): handle input"
                    event_path.write_text(json.dumps(event), encoding="utf-8")
                    self.assertEqual(main(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
