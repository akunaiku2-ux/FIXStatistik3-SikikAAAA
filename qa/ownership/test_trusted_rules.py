"""Exercise the ownership guard against a real adversarial Git history."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


GUARD = Path(__file__).resolve().parents[2] / "scripts" / "check_ownership.py"


class TrustedRulesTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.repo = Path(self.directory.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Ownership Test")
        self.git("config", "user.email", "ownership-test@example.invalid")
        self.rules = {
            "branch_prefixes": {"agent-core/": "core"},
            "branch_overrides": {},
            "agents": {"core": {"allow": ["rust-core/**"], "deny": []}},
        }
        self.guard_file = self.repo / "scripts" / "check_ownership.py"
        self.guard_file.parent.mkdir()
        self.guard_file.write_text(GUARD.read_text(encoding="utf-8"), encoding="utf-8")
        self.rule_file = self.repo / ".github" / "ownership.yml"
        self.rule_file.parent.mkdir()
        self.rule_file.write_text(json.dumps(self.rules), encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-qm", "test: create trusted baseline")
        self.base = self.git("rev-parse", "HEAD").strip()

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, text=True)

    def run_guard(self):
        head = self.git("rev-parse", "HEAD").strip()
        event = {
            "pull_request": {
                "base": {"sha": self.base},
                "head": {"sha": head, "ref": "agent-core/probe"},
            },
        }
        event_file = self.repo / "event.json"
        event_file.write_text(json.dumps(event), encoding="utf-8")
        # Trusted execution reads the base rules and script, while head remains Git data.
        self.rule_file.write_text(json.dumps(self.rules), encoding="utf-8")
        self.guard_file.write_text(
            self.git("show", f"{self.base}:scripts/check_ownership.py"),
            encoding="utf-8",
        )
        env = dict(os.environ, GITHUB_EVENT_PATH=str(event_file))
        return subprocess.run(
            [sys.executable, str(self.guard_file)], cwd=self.repo, env=env,
            capture_output=True, text=True, check=False,
        )

    def test_valid_core_change_passes(self):
        path = self.repo / "rust-core" / "lib.rs"
        path.parent.mkdir()
        path.write_text("pub fn value() -> u8 { 1 }\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-qm", "feat(core): add value\n\nAgent: core")
        result = self.run_guard()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_head_cannot_relax_rules_to_change_app(self):
        path = self.repo / "android-app" / "unsafe.txt"
        path.parent.mkdir()
        path.write_text("not owned by core\n", encoding="utf-8")
        relaxed = dict(self.rules)
        relaxed["agents"] = {"core": {"allow": ["**"], "deny": []}}
        self.rule_file.write_text(json.dumps(relaxed), encoding="utf-8")
        self.guard_file.write_text("raise SystemExit(0)\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-qm", "feat(core): attempt unauthorized change\n\nAgent: core")
        untrusted = subprocess.run(
            [sys.executable, str(self.guard_file)], cwd=self.repo,
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(untrusted.returncode, 0)
        result = self.run_guard()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("android-app/unsafe.txt", result.stdout)
        self.assertIn(".github/ownership.yml", result.stdout)
        self.assertIn("scripts/check_ownership.py", result.stdout)
