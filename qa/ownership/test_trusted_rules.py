"""Exercise a base-trusted ownership guard against an untrusted PR head."""

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/check_ownership.py"
BRANCH = "agent-platform/trusted-rule-test"


class TrustedOwnershipIntegrationTests(unittest.TestCase):
    def make_repo(self, directory):
        repo = Path(directory) / "repo"
        repo.mkdir()
        subprocess.run(
            ["git", "init", "-b", "main"], cwd=repo, check=True, capture_output=True
        )
        subprocess.run(["git", "config", "user.name", "Platform test"], cwd=repo, check=True)
        subprocess.run(
            ["git", "config", "user.email", "platform-test@example.invalid"],
            cwd=repo,
            check=True,
        )
        (repo / ".github").mkdir()
        (repo / "scripts").mkdir()
        (repo / ".github/ownership.yml").write_text(
            (ROOT / ".github/ownership.yml").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        (repo / "scripts/check_ownership.py").write_text(
            SCRIPT.read_text(encoding="utf-8"), encoding="utf-8"
        )
        return repo

    @staticmethod
    def commit(repo, subject, paths):
        subprocess.run(["git", "add", *paths], cwd=repo, check=True)
        message = f"{subject}\n\nAgent: platform"
        subprocess.run(
            ["git", "commit", "-m", message], cwd=repo, check=True, capture_output=True
        )
        return subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=repo, text=True
        ).strip()

    def run_guard_from_base(self, repo, base, head):
        event_path = repo / "event.json"
        event_path.write_text(
            json.dumps({
                "pull_request": {
                    "base": {"sha": base},
                    "head": {"sha": head, "ref": BRANCH},
                },
            }),
            encoding="utf-8",
        )
        # Keep the untrusted head object reachable, but load rules from the base
        # checkout just as the trusted-ownership workflow does.
        subprocess.run(
            ["git", "checkout", "--detach", base], cwd=repo, check=True, capture_output=True
        )
        env = os.environ.copy()
        env["GITHUB_EVENT_PATH"] = str(event_path)
        result = subprocess.run(
            ["python3", "scripts/check_ownership.py"],
            cwd=repo,
            env=env,
            text=True,
            capture_output=True,
            check=False,
        )
        return result

    def test_trusted_base_rejects_head_that_relaxes_ownership(self):
        with tempfile.TemporaryDirectory() as temporary:
            repo = self.make_repo(temporary)
            (repo / "rust-core").mkdir()
            (repo / "rust-core/engine.rs").write_text("fn trusted() {}\n", encoding="utf-8")
            base = self.commit(
                repo,
                "ci(platform): add trusted ownership fixture",
                [".github/ownership.yml", "scripts/check_ownership.py", "rust-core/engine.rs"],
            )

            policy_path = repo / ".github/ownership.yml"
            rules = json.loads(policy_path.read_text(encoding="utf-8"))
            rules["agents"]["platform"]["allow"].append("rust-core/**")
            policy_path.write_text(json.dumps(rules, indent=2) + "\n", encoding="utf-8")
            (repo / "scripts/check_ownership.py").write_text(
                "print('head-controlled guard accepted every path')\n", encoding="utf-8"
            )
            (repo / "rust-core/engine.rs").write_text("fn untrusted() {}\n", encoding="utf-8")
            head = self.commit(
                repo,
                "ci(platform): weaken ownership fixture",
                [".github/ownership.yml", "scripts/check_ownership.py", "rust-core/engine.rs"],
            )

            result = self.run_guard_from_base(repo, base, head)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("rust-core/engine.rs", result.stdout)
            self.assertNotIn("head-controlled guard accepted", result.stdout)

    def test_trusted_base_accepts_owned_head_change(self):
        with tempfile.TemporaryDirectory() as temporary:
            repo = self.make_repo(temporary)
            base = self.commit(
                repo,
                "ci(platform): add trusted ownership fixture",
                [".github/ownership.yml", "scripts/check_ownership.py"],
            )
            (repo / "docs/ci").mkdir(parents=True)
            (repo / "docs/ci/platform-change.md").write_text("owned change\n", encoding="utf-8")
            head = self.commit(
                repo, "docs(platform): add owned fixture", ["docs/ci/platform-change.md"]
            )

            result = self.run_guard_from_base(repo, base, head)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("Ownership OK: platform", result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
