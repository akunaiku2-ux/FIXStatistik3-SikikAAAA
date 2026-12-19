"""Tests for the generated repository status report."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import status


class StatusTests(unittest.TestCase):
    @staticmethod
    def write_minimal_sources(root):
        for agent, ledger, journal in status.AGENTS:
            ledger_path = root / ledger
            journal_path = root / journal
            ledger_path.parent.mkdir(parents=True, exist_ok=True)
            ledger_path.write_text(
                f"| {agent[0]}-001 | Audit | Criteria | DONE | evidence |\n",
                encoding="utf-8",
            )
            journal_path.write_text(f"# JOURNAL {agent}\n\n## checkpoint {agent}\n", encoding="utf-8")

    def test_parse_ledger_counts_only_task_rows(self):
        text = """\
| ID | Tugas | Kriteria | Status | Bukti |
|---|---|---|---|---|
| P-001 | Audit | Selesai | DONE | #1 |
| P-002 | Guard | Tes | IN_PROGRESS | |
| P-003 | Settings | Bukti | BLOCKED_EXTERNAL | |
| P-004 | Docs | B.9 | TODO | |
"""
        result = status.parse_ledger(text, "ledger fixture")
        self.assertEqual(result["counts"], {
            "DONE": 1,
            "IN_PROGRESS": 1,
            "BLOCKED_EXTERNAL": 1,
            "TODO": 1,
        })
        self.assertEqual([task["id"] for task in result["tasks"]], ["P-001", "P-002", "P-003", "P-004"])

    def test_parse_ledger_rejects_unknown_task_state(self):
        with self.assertRaisesRegex(status.StatusError, "unknown task state"):
            status.parse_ledger("| P-001 | Audit | Criteria | PAUSED | |", "ledger fixture")

    def test_last_journal_heading_uses_latest_entry(self):
        journal = "# JOURNAL\n\n## 2026-01-01 — First\n\ntext\n\n## 2026-01-02 — Latest\n"
        self.assertEqual(status.last_journal_heading(journal), "2026-01-02 — Latest")
        with self.assertRaisesRegex(status.StatusError, "no level-two"):
            status.last_journal_heading("# empty journal")

    def test_issue_parser_groups_all_labels_and_escapes_titles(self):
        payload = [
            {
                "number": 48,
                "title": "bad | [link](javascript:x) <script>\nnew line",
                "url": "https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/48",
                "labels": [{"name": "for:platform"}, {"name": "for:core"}],
            },
            {
                "number": 50,
                "title": "Commit policy",
                "url": "https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/50",
                "labels": [{"name": "for:platform"}],
            },
        ]
        issues = status.parse_issues(payload)
        rendered = "\n".join(status.render_issues(issues))
        self.assertIn("`for:core` (1)", rendered)
        self.assertIn("`for:platform` (2)", rendered)
        self.assertIn("- [#48] —", rendered)
        self.assertIn(r"bad \| \[link\]\(javascript:x\) &lt;script&gt; new line", rendered)
        self.assertIn("Jumlah Issue unik: 2", rendered)
        self.assertNotIn("<script>", rendered)
        self.assertNotIn("javascript:x](", rendered)

    def test_issue_parser_rejects_foreign_url_and_duplicate_number(self):
        foreign = [{
            "number": 1,
            "title": "foreign",
            "url": "https://example.invalid/issues/1",
            "labels": [],
        }]
        with self.assertRaisesRegex(status.StatusError, "URL outside"):
            status.parse_issues(foreign)
        duplicate = [
            {
                "number": 1,
                "title": "first",
                "url": "https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/1",
                "labels": [],
            },
            {
                "number": 1,
                "title": "second",
                "url": "https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/1",
                "labels": [],
            },
        ]
        with self.assertRaisesRegex(status.StatusError, "appears more than once"):
            status.parse_issues(duplicate)

    def test_github_issue_failure_does_not_become_empty_issue_list(self):
        failed = subprocess.CompletedProcess(args=["gh"], returncode=1, stdout="", stderr="permission denied")
        with patch.object(status.subprocess, "run", return_value=failed):
            with self.assertRaisesRegex(status.StatusError, "failed with exit code 1"):
                status.fetch_open_issues()

    def test_status_check_detects_stale_output_without_rewriting(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.write_minimal_sources(root)
            issue_snapshot = root / "issues.json"
            issue_snapshot.write_text("[]", encoding="utf-8")
            output = root / "docs/STATUS.md"
            with patch.object(status, "ROOT", root):
                self.assertEqual(
                    status.main(["--issues-json", str(issue_snapshot)]),
                    0,
                )
                self.assertEqual(
                    status.main(["--check", "--issues-json", str(issue_snapshot)]),
                    0,
                )
                current = output.read_text(encoding="utf-8")
                output.write_text(current + "stale\n", encoding="utf-8")
                self.assertEqual(
                    status.main(["--check", "--issues-json", str(issue_snapshot)]),
                    1,
                )
                self.assertEqual(output.read_text(encoding="utf-8"), current + "stale\n")

    def test_failed_github_read_does_not_overwrite_status(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / "docs/STATUS.md"
            output.parent.mkdir(parents=True)
            output.write_text("preserve this snapshot\n", encoding="utf-8")
            with patch.object(status, "ROOT", root), patch.object(
                status, "fetch_open_issues", side_effect=status.StatusError("API unavailable")
            ):
                self.assertEqual(status.main([]), 2)
            self.assertEqual(output.read_text(encoding="utf-8"), "preserve this snapshot\n")

    def test_catalog_counts_and_rejects_duplicate_or_unknown_methods(self):
        catalog = {
            "contract": "1.0",
            "methods": [
                {"id": "general.mean", "status": "implemented"},
                {"id": "econ.arima", "status": "planned"},
                {"id": "sem.pls", "status": "planned"},
            ],
        }
        counts = status.parse_catalog(catalog)
        self.assertEqual(counts["implemented"], 1)
        self.assertEqual(counts["planned"], 2)
        catalog["methods"].append({"id": "general.mean", "status": "planned"})
        with self.assertRaisesRegex(status.StatusError, "duplicate method id"):
            status.parse_catalog(catalog)
        with self.assertRaisesRegex(status.StatusError, "unsupported status"):
            status.parse_catalog({"methods": [{"id": "general.mean", "status": "unknown"}]})

    def test_app_parser_fixture_is_not_a_product_catalog(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "android-app/engine-api/src/test/resources/fixtures/method-catalog.json"
            fixture.parent.mkdir(parents=True)
            fixture.write_text('{"methods":[{"id":"fixture","status":"implemented"}]}', encoding="utf-8")
            self.assertIsNone(status.discover_catalog(root))

    def test_oracle_summary_counts_only_known_statuses(self):
        report = {
            "generated_at": "2026-12-19T00:00:00Z",
            "methods": [
                {"id": "one", "status": "pass"},
                {"id": "two", "status": "fail"},
                {"id": "three", "status": "not_implemented"},
                {"id": "four", "status": "skipped"},
            ],
        }
        summary = status.summarize_oracle_json(report, "report fixture")
        self.assertEqual(summary, "4 metode: 1 pass, 1 fail, 1 not_implemented, 1 status lain/tidak dikenal")
        self.assertEqual(status.report_timestamp(report), "2026-12-19T00:00:00Z")

    def test_render_status_marks_missing_catalog_and_oracle_as_unavailable(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for agent, ledger, journal in status.AGENTS:
                ledger_path = root / ledger
                journal_path = root / journal
                ledger_path.parent.mkdir(parents=True, exist_ok=True)
                ledger_path.write_text(
                    f"| {agent[0]}-001 | Audit | Criteria | DONE | evidence |\n"
                    f"| {agent[0]}-002 | Next | Criteria | IN_PROGRESS | |\n",
                    encoding="utf-8",
                )
                journal_path.write_text(
                    f"# JOURNAL {agent}\n\n## 2026-12-19 — {agent} checkpoint\n",
                    encoding="utf-8",
                )
            rendered = status.render_status(
                root,
                [],
                generated_at="2026-12-19T00:00:00Z",
            )
        self.assertIn("2026-12-19T00:00:00Z", rendered)
        self.assertIn("CORE checkpoint", rendered)
        self.assertIn("APP checkpoint", rendered)
        self.assertIn("PLATFORM checkpoint", rendered)
        self.assertIn("jumlah `implemented`", rendered)
        self.assertIn("bukan `0 / 0`", rendered)
        self.assertIn("Belum ada laporan oracle", rendered)
        self.assertIn("Tidak ada Issue terbuka", rendered)

    def test_catalog_and_report_are_summarized_from_exported_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for agent, ledger, journal in status.AGENTS:
                ledger_path = root / ledger
                journal_path = root / journal
                ledger_path.parent.mkdir(parents=True, exist_ok=True)
                ledger_path.write_text(f"| {agent[0]}-001 | Audit | Criteria | DONE | evidence |\n", encoding="utf-8")
                journal_path.write_text(f"# JOURNAL {agent}\n\n## checkpoint {agent}\n", encoding="utf-8")
            report_dir = root / status.REPORT_DIRECTORY
            report_dir.mkdir(parents=True)
            (report_dir / "method-catalog.json").write_text(
                json.dumps({"methods": [
                    {"id": "general.mean", "status": "implemented"},
                    {"id": "general.median", "status": "planned"},
                ]}),
                encoding="utf-8",
            )
            (report_dir / "latest.json").write_text(
                json.dumps({"generated_at": "2026-12-19T00:00:00Z", "methods": [{"id": "general.mean", "status": "pass"}]}),
                encoding="utf-8",
            )
            rendered = status.render_status(root, [], generated_at="2026-12-19T00:00:00Z")
        self.assertIn("`implemented`: 1; `planned`: 1; total: 2", rendered)
        self.assertIn("1 metode: 1 pass, 0 fail, 0 not_implemented", rendered)
        self.assertIn("qa/oracle-harness/reports/latest.json", rendered)


if __name__ == "__main__":
    unittest.main(verbosity=2)
