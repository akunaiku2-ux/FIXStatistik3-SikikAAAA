"""Tests for agent path and commit-trailer ownership rules."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import check_ownership as guard


class OwnershipTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rules = guard.load_rules(Path(__file__).resolve().parents[2] / ".github/ownership.yml")

    def test_agent_prefix_and_known_arena_branch(self):
        self.assertEqual(guard.identify_agent("agent-core/fix-ols", self.rules), "core")
        self.assertEqual(guard.identify_agent("arena/077cc263-fixstatistik3-sikikaaaa", self.rules), "app")
        self.assertEqual(guard.identify_agent("arena/e09150ce-fixstatistik3-sikikaaaa", self.rules), "core")
        self.assertEqual(guard.identify_agent("arena/18c666af-fixstatistik3-sikikaaaa", self.rules), "core")
        self.assertIsNone(guard.identify_agent("contributor/example", self.rules))

    def test_platform_and_app_bridge_boundary(self):
        self.assertTrue(guard.allowed("platform", "android-app/engine-bridge/build.gradle.kts", self.rules))
        self.assertFalse(guard.allowed("app", "android-app/engine-bridge/build.gradle.kts", self.rules))
        self.assertTrue(guard.allowed("app", "android-app/app/src/Main.kt", self.rules))
        self.assertFalse(guard.allowed("platform", "android-app/app/src/Main.kt", self.rules))

    def test_core_and_shared_paths_are_isolated(self):
        self.assertTrue(guard.allowed("core", "rust-core/stat-engine/lib.rs", self.rules))
        self.assertFalse(guard.allowed("platform", "rust-core/stat-engine/lib.rs", self.rules))
        self.assertTrue(guard.allowed("platform", "contracts/v1/request.schema.json", self.rules))
        self.assertFalse(guard.allowed("core", "contracts/v1/request.schema.json", self.rules))

    def test_agent_specific_documents(self):
        self.assertTrue(guard.allowed("core", "docs/adr/CORE-0001.md", self.rules))
        self.assertFalse(guard.allowed("app", "docs/adr/CORE-0001.md", self.rules))
        self.assertTrue(guard.allowed("app", "docs/design/example.md", self.rules))
        self.assertFalse(guard.allowed("platform", "docs/design/example.md", self.rules))
        self.assertFalse(guard.allowed("platform", "docs/progress/core/LEDGER.md", self.rules))

    def test_agent_trailer_must_be_last_line(self):
        self.assertTrue(guard.valid_trailer("fix(core): test\n\nAgent: core\n", "core"))
        self.assertTrue(guard.valid_trailer("fix(core): test\n\nAgent: core\n\nCo-authored-by: Bot <bot@example.com>\n", "core"))
        self.assertFalse(guard.valid_trailer("fix(core): test\n\nAgent: app\n", "core"))
        self.assertFalse(guard.valid_trailer("fix(core): test\n\nAgent: core\nnot a trailer\n", "core"))

    def test_untrusted_path_cannot_inject_log_commands(self):
        path = "android-app/unsafe\n::warning::injected"
        shown = guard.display_path(path)
        self.assertNotIn("\n", shown)
        self.assertIn("\\n", shown)

    def test_invalid_paths_do_not_bypass_boundaries(self):
        for path in ("../rust-core/a", "/rust-core/a", "android-app/../rust-core/a"):
            self.assertFalse(guard.allowed("app", path, self.rules))


if __name__ == "__main__":
    unittest.main(verbosity=2)
