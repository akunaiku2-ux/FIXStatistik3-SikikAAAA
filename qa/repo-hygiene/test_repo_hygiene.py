"""Unit tests for repository hygiene checks."""

import contextlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import check_repo_hygiene as hygiene


class HygieneTests(unittest.TestCase):
    def test_backup_and_scratch_paths(self):
        for path in ("x/a.orig", "x/a.bak", "temp/note.txt", "x/misc/a", "old/file.py"):
            with self.subTest(path=path):
                self.assertTrue(hygiene.path_issues(path, 10))
        self.assertFalse(hygiene.path_issues("docs/temporary-design.md", 10))

    def test_annotation_escapes_untrusted_path_and_message(self):
        path = "docs/odd%,name:part\n::warning::fake.md"
        message = "possible issue%\r\n::warning::fake"
        annotation = hygiene.annotation(path, message, line=7)
        self.assertEqual(
            annotation,
            "::error file=docs/odd%25%2Cname%3Apart%0A%3A%3Awarning%3A%3Afake.md,line=7"
            "::possible issue%25%0D%0A::warning::fake",
        )
        self.assertEqual(len(annotation.splitlines()), 1)
        self.assertEqual(
            hygiene.annotation("a.bak", "bad path"),
            "::error file=a.bak::bad path",
        )

    def test_oversize_file(self):
        self.assertTrue(hygiene.path_issues("data.txt", hygiene.MAX_FILE_SIZE + 1))
        self.assertFalse(hygiene.path_issues("data.txt", hygiene.MAX_FILE_SIZE))

    def test_comment_todo_requires_issue_reference(self):
        self.assertTrue(hygiene.text_issues("x.py", "# " + "TO" + "DO implement this\n"))
        self.assertFalse(hygiene.text_issues("x.py", "# " + "TO" + "DO #123 implement this\n"))
        self.assertFalse(hygiene.text_issues("ledger.md", "| P-001 | TO" + "DO |\n"))

    def test_fixme_comment_requires_issue_reference(self):
        self.assertTrue(hygiene.text_issues("x.py", "# " + "FIX" + "ME handle input\n"))
        self.assertFalse(hygiene.text_issues("x.py", "# " + "FIX" + "ME #123 handle input\n"))

    def test_emoji_in_code_and_commit_message(self):
        emoji = chr(0x1F680)
        self.assertTrue(hygiene.text_issues("x.py", "print('" + emoji + "')"))
        self.assertTrue(hygiene.commit_issues("fix: launch " + emoji))
        self.assertFalse(hygiene.commit_issues("fix: handle input"))

    def test_event_commit_scan_checks_only_new_commit_range(self):
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            subprocess.run(["git", "init", "-b", "main"], cwd=repo, check=True, capture_output=True)
            subprocess.run(["git", "config", "user.name", "Hygiene test"], cwd=repo, check=True)
            subprocess.run(["git", "config", "user.email", "hygiene@example.invalid"], cwd=repo, check=True)
            (repo / "fixture.txt").write_text("base\n", encoding="utf-8")
            subprocess.run(["git", "add", "fixture.txt"], cwd=repo, check=True)
            subprocess.run(["git", "commit", "-m", "docs(platform): add base fixture"], cwd=repo, check=True, capture_output=True)
            base = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
            emoji = chr(0x1F680)
            subprocess.run(["git", "commit", "--allow-empty", "-m", "fix(platform): launch " + emoji], cwd=repo, check=True, capture_output=True)
            head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
            event_path = repo / "event.json"
            event_path.write_text(json.dumps({"before": base, "after": head}), encoding="utf-8")
            real_check_output = subprocess.check_output

            def check_output_in_fixture(args, **kwargs):
                return real_check_output(args, cwd=repo, **kwargs)

            with patch.dict("os.environ", {"GITHUB_EVENT_PATH": str(event_path)}):
                with patch.object(hygiene.subprocess, "check_output", side_effect=check_output_in_fixture):
                    self.assertEqual(hygiene.event_commit_issues(), [head])

    def test_detects_private_key_and_secret_token(self):
        key = "-----BEGIN " + "PRIVATE KEY-----"
        token = "gh" + "p_" + "a" * 36
        self.assertTrue(hygiene.text_issues("x.txt", key))
        self.assertTrue(hygiene.text_issues("x.txt", token))
        self.assertFalse(hygiene.text_issues("x.txt", "example: gh" + "p_REDACTED"))

    def test_additional_secret_patterns(self):
        github = "github" + "_pat_" + "a" * 40
        aws = "AK" + "IA" + "A" * 16
        slack = "xox" + "b-" + "1" * 24
        for candidate in (github, aws, slack):
            with self.subTest(kind=candidate[:4]):
                problems = hygiene.text_issues("config.txt", candidate)
                self.assertTrue(problems)
                self.assertNotIn(candidate, str(problems))
        self.assertFalse(hygiene.text_issues("config.txt", "AK" + "IA_SHORT"))

    def test_binary_file_secret_patterns_do_not_leak_values(self):
        token = ("gh" + "p_" + "a" * 36).encode("ascii")
        data = b"binary\x00header\n" + token + b"\xff\n"
        issues = hygiene.binary_secret_issues(data)
        self.assertEqual(issues, [(2, "possible secret; investigate without posting its value")])
        self.assertNotIn(token.decode("ascii"), str(issues))
        self.assertFalse(hygiene.binary_secret_issues(b"safe\x00data\xff"))

    def test_main_scans_nul_and_invalid_utf8_without_printing_secrets(self):
        token = ("gh" + "p_" + "b" * 36).encode("ascii")
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "binary.dat"
            path.write_bytes(b"\x00\xff\n" + token)
            output = io.StringIO()
            with patch.object(hygiene, "tracked_files", return_value=[str(path)]), \
                    patch.object(hygiene, "event_commit_issues", return_value=[]), \
                    contextlib.redirect_stdout(output):
                self.assertEqual(hygiene.main(), 1)
            self.assertIn("line=2", output.getvalue())
            self.assertNotIn(token.decode("ascii"), output.getvalue())

    def test_emoji_in_markdown(self):
        self.assertTrue(hygiene.text_issues("docs/x.md", "text " + chr(0x1F680)))
        flag = chr(0x1F1EE) + chr(0x1F1E9)
        self.assertTrue(hygiene.text_issues("docs/x.md", "flag " + flag))
        self.assertFalse(hygiene.text_issues("docs/x.md", "math: ≤ ± α"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
