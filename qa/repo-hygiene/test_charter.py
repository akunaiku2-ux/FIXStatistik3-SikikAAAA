"""Ensure the shared Charter remains an exact copy of all three agent prompts."""

from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
START = "\n# BAGIAN A — KESEPAKATAN BERSAMA".encode("utf-8")
END = "\n# BAGIAN B:".encode("utf-8")


def bag_a(path):
    content = path.read_bytes()
    start = content.index(START) + 1
    end = content.index(END, start)
    return content[start:end]


class CharterCopyTests(unittest.TestCase):
    def test_shared_charter_matches_all_agent_prompt_copies_byte_for_byte(self):
        prompts = [bag_a(ROOT / f"docs/agents/{agent}/MASTER_PROMPT.md") for agent in ("core", "app", "platform")]
        charter = (ROOT / "docs/CHARTER.md").read_bytes()
        self.assertEqual(prompts[0], prompts[1])
        self.assertEqual(prompts[0], prompts[2])
        self.assertEqual(charter, prompts[0])


if __name__ == "__main__":
    unittest.main(verbosity=2)
