#!/usr/bin/env python3
"""Generate docs/STATUS.md from agent records and live GitHub issue data."""

from collections import Counter, defaultdict
from datetime import datetime, timezone
import argparse
import html
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "akunaiku2-ux/FIXStatistik3-SikikAAAA"
AGENTS = (
    ("CORE", "docs/progress/core/LEDGER.md", "docs/progress/core/JOURNAL.md"),
    ("APP", "docs/progress/app/LEDGER.md", "docs/progress/app/JOURNAL.md"),
    ("PLATFORM", "docs/progress/platform/LEDGER.md", "docs/progress/platform/JOURNAL.md"),
)
TASK_STATES = ("DONE", "IN_PROGRESS", "BLOCKED_EXTERNAL", "TODO")
CATALOG_PATHS = (
    "qa/oracle-harness/reports/method-catalog.json",
    "rust-core/method-catalog.json",
)
REPORT_DIRECTORY = "qa/oracle-harness/reports"
MAX_REPORT_BYTES = 5_000_000
ISSUE_URL = re.compile(
    r"^https://github\.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/(\d+)$"
)


class StatusError(RuntimeError):
    """Raised when an input cannot safely be represented in the status report."""


def markdown_text(value):
    """Collapse and escape untrusted plain text for a Markdown paragraph/table."""
    value = " ".join(str(value).split())
    value = html.escape(value, quote=False)
    return re.sub(r"([\\`*_{}\[\]()#+\-.!|])", r"\\\1", value)


def inline_code(value):
    """Render a short value as an inline code span without delimiter injection."""
    value = " ".join(str(value).split()).replace("`", "")
    return f"`{value}`"


def parse_ledger(text, source="ledger"):
    """Parse task rows and state counts from a PLATFORM ledger table."""
    counts = Counter({state: 0 for state in TASK_STATES})
    tasks = []
    for line_number, line in enumerate(text.splitlines(), 1):
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 5 or not re.fullmatch(r"[A-Z]-\d+(?:\.\d+)*", cells[0]):
            continue
        task_id, title, state = cells[0], cells[1], cells[3]
        if state not in TASK_STATES:
            raise StatusError(
                f"{source}:{line_number}: unknown task state {state!r} for {task_id}"
            )
        counts[state] += 1
        tasks.append({"id": task_id, "title": title, "state": state})
    if not tasks:
        raise StatusError(f"{source}: no task rows with recognized states were found")
    return {"counts": counts, "tasks": tasks}


def last_journal_heading(text, source="journal"):
    """Return the newest level-two journal heading, or fail on an empty journal."""
    headings = re.findall(r"^##\s+(.+?)\s*$", text, flags=re.MULTILINE)
    if not headings:
        raise StatusError(f"{source}: no level-two journal entry was found")
    return headings[-1]


def load_agent_snapshot(root):
    """Read all three agent ledgers and journals from the selected worktree."""
    result = []
    for agent, ledger_name, journal_name in AGENTS:
        ledger_path = root / ledger_name
        journal_path = root / journal_name
        try:
            ledger_text = ledger_path.read_text(encoding="utf-8")
            journal_text = journal_path.read_text(encoding="utf-8")
        except OSError as error:
            raise StatusError(f"cannot read {ledger_path.relative_to(root)} or {journal_path.relative_to(root)}: {error}") from error
        result.append(
            {
                "agent": agent,
                "ledger": parse_ledger(ledger_text, ledger_name),
                "journal": last_journal_heading(journal_text, journal_name),
            }
        )
    return result


def parse_issues(payload):
    """Validate GitHub CLI issue JSON and normalize labels without trusting titles."""
    if not isinstance(payload, list):
        raise StatusError("Issue data must be a JSON array")
    normalized = []
    seen = set()
    for index, issue in enumerate(payload):
        if not isinstance(issue, dict):
            raise StatusError(f"Issue entry {index} must be an object")
        number = issue.get("number")
        if isinstance(number, bool) or not isinstance(number, int) or number <= 0:
            raise StatusError(f"Issue entry {index} has an invalid number")
        if number in seen:
            raise StatusError(f"Issue #{number} appears more than once")
        seen.add(number)
        title = issue.get("title")
        if not isinstance(title, str):
            raise StatusError(f"Issue #{number} has no string title")
        url = issue.get("url") or issue.get("html_url")
        match = ISSUE_URL.fullmatch(url) if isinstance(url, str) else None
        if not match or int(match.group(1)) != number:
            raise StatusError(f"Issue #{number} has a URL outside the expected repository")
        raw_labels = issue.get("labels", [])
        if not isinstance(raw_labels, list):
            raise StatusError(f"Issue #{number} labels must be an array")
        labels = set()
        for label in raw_labels:
            name = label.get("name") if isinstance(label, dict) else label
            if not isinstance(name, str) or not name.strip():
                continue
            labels.add(name.strip())
        if not labels:
            labels.add("tanpa-label")
        normalized.append(
            {
                "number": number,
                "title": title,
                "url": url,
                "labels": sorted(labels),
            }
        )
    return sorted(normalized, key=lambda item: item["number"])


def fetch_open_issues():
    """Fetch all open repository issues; never turn an API failure into zero issues."""
    command = [
        "gh",
        "issue",
        "list",
        "--repo",
        REPOSITORY,
        "--state",
        "open",
        "--limit",
        "1000",
        "--json",
        "number,title,labels,url",
    ]
    try:
        result = subprocess.run(
            command,
            cwd=ROOT,
            check=False,
            capture_output=True,
            text=True,
            timeout=60,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        raise StatusError(f"could not run `gh issue list`: {error}") from error
    if result.returncode:
        detail = " ".join(result.stderr.split())[:600] or "no diagnostic was returned"
        raise StatusError(f"`gh issue list` failed with exit code {result.returncode}: {detail}")
    try:
        payload = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise StatusError("`gh issue list` returned invalid JSON") from error
    return parse_issues(payload)


def load_issue_fixture(path):
    """Read a local JSON issue snapshot, primarily for deterministic tests."""
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise StatusError(f"cannot read issue JSON {path}: {error}") from error
    except json.JSONDecodeError as error:
        raise StatusError(f"issue JSON {path} is invalid") from error
    return parse_issues(payload)


def wrapped_issue(issue, width=78):
    """Format one issue as safe Markdown lines with a short reference link."""
    prefix = f"- [#{issue['number']}] — "
    words = markdown_text(issue["title"]).split()
    lines = []
    current = prefix
    for word in words:
        separator = "" if current.endswith(" ") else " "
        if len(current) + len(separator) + len(word) > width and current != prefix:
            lines.append(current.rstrip())
            current = "  " + word
        else:
            current += separator + word
    lines.append(current.rstrip())
    return lines


def render_issues(issues):
    """Render every open issue under each of its labels."""
    groups = defaultdict(list)
    for issue in issues:
        for label in issue["labels"]:
            groups[label].append(issue)
    if not groups:
        return ["- Tidak ada Issue terbuka yang ditemukan melalui GitHub API."]
    lines = []
    for label in sorted(groups, key=str.casefold):
        lines.extend([f"### {inline_code(label)} ({len(groups[label])})", ""])
        for issue in groups[label]:
            lines.extend(wrapped_issue(issue))
        lines.append("")
    if any(len(issue["labels"]) > 1 for issue in issues):
        lines.append(
            f"Jumlah Issue unik: {len(issues)}; Issue berlabel ganda muncul pada setiap kelompoknya."
        )
    else:
        lines.append(f"Jumlah Issue unik: {len(issues)}.")
    return lines


def resolve_relative(root, path):
    path = Path(path)
    return path if path.is_absolute() else root / path


def display_path(root, path):
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return str(path)


def discover_catalog(root, explicit_path=None):
    """Find the exported A.7.4 catalog, excluding APP parser/test fixtures."""
    if explicit_path is not None:
        candidate = resolve_relative(root, explicit_path)
        if not candidate.is_file():
            raise StatusError(f"catalog file does not exist: {candidate}")
        return candidate
    for relative in CATALOG_PATHS:
        candidate = root / relative
        if candidate.is_file() and not candidate.is_symlink():
            return candidate
    return None


def parse_catalog(payload, source="catalog"):
    """Count implemented and planned methods in a canonical A.7.4 JSON export."""
    if not isinstance(payload, dict) or not isinstance(payload.get("methods"), list):
        raise StatusError(f"{source}: expected an object with a methods array")
    counts = Counter({"implemented": 0, "planned": 0})
    seen = set()
    for index, method in enumerate(payload["methods"]):
        if not isinstance(method, dict):
            raise StatusError(f"{source}: method {index} must be an object")
        method_id = method.get("id")
        state = method.get("status")
        if not isinstance(method_id, str) or not method_id.strip():
            raise StatusError(f"{source}: method {index} has no string id")
        if method_id in seen:
            raise StatusError(f"{source}: duplicate method id {method_id!r}")
        seen.add(method_id)
        if not isinstance(state, str) or state not in counts:
            raise StatusError(f"{source}: method {method_id!r} has unsupported status {state!r}")
        counts[state] += 1
    return counts


def catalog_snapshot(root, explicit_path=None):
    path = discover_catalog(root, explicit_path)
    if path is None:
        return None
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise StatusError(f"cannot read catalog {path}: {error}") from error
    except json.JSONDecodeError as error:
        raise StatusError(f"catalog {path} is invalid JSON") from error
    counts = parse_catalog(payload, display_path(root, path))
    return {"path": path, "counts": counts, "total": sum(counts.values())}


def report_timestamp(payload):
    """Return a bounded timestamp field from a report, if one is provided."""
    if not isinstance(payload, dict):
        return None
    for key in ("generated_at", "created_at", "timestamp", "run_started_at"):
        value = payload.get(key)
        if isinstance(value, str) and value.strip():
            return " ".join(value.split())[:100]
    return None


def summarize_oracle_json(payload, source):
    """Summarize per-method statuses without treating unknown statuses as passes."""
    records = None
    if isinstance(payload, dict):
        for key in ("methods", "results"):
            if isinstance(payload.get(key), list):
                records = payload[key]
                break
    if records is not None:
        counts = Counter({"pass": 0, "fail": 0, "not_implemented": 0, "other": 0})
        for index, record in enumerate(records):
            if not isinstance(record, dict):
                raise StatusError(f"{source}: oracle result {index} must be an object")
            state = record.get("status")
            if isinstance(state, str) and state in ("pass", "fail", "not_implemented"):
                counts[state] += 1
            else:
                counts["other"] += 1
        summary = (
            f"{sum(counts.values())} metode: {counts['pass']} pass, "
            f"{counts['fail']} fail, {counts['not_implemented']} not_implemented"
        )
        if counts["other"]:
            summary += f", {counts['other']} status lain/tidak dikenal"
        return summary
    summary = payload.get("summary") if isinstance(payload, dict) else None
    if isinstance(summary, dict):
        aliases = {
            "pass": ("pass", "passed"),
            "fail": ("fail", "failed"),
            "not_implemented": ("not_implemented",),
        }
        values = {}
        for state, keys in aliases.items():
            value = next((summary[key] for key in keys if key in summary), None)
            if isinstance(value, int) and not isinstance(value, bool) and value >= 0:
                values[state] = value
        if values:
            return ", ".join(f"{state}: {values[state]}" for state in aliases if state in values)
    return "JSON valid, tetapi ringkasan status metode tidak tersedia"


def discover_oracle_report(root, explicit_path=None):
    if explicit_path is not None:
        candidate = resolve_relative(root, explicit_path)
        if not candidate.is_file():
            raise StatusError(f"oracle report does not exist: {candidate}")
        return candidate
    directory = root / REPORT_DIRECTORY
    if not directory.is_dir():
        return None
    candidates = [
        path
        for path in directory.rglob("*")
        if path.is_file()
        and not path.is_symlink()
        and path.name != "method-catalog.json"
        and path.suffix.lower() in (".json", ".md")
    ]
    if not candidates:
        return None

    def sort_key(path):
        timestamp = None
        if path.suffix.lower() == ".json":
            try:
                if path.stat().st_size <= MAX_REPORT_BYTES:
                    payload = json.loads(path.read_text(encoding="utf-8"))
                    timestamp = report_timestamp(payload)
            except (OSError, UnicodeDecodeError, json.JSONDecodeError):
                # The selected report is validated below; discovery only ranks candidates.
                pass
        if timestamp:
            try:
                parsed = datetime.fromisoformat(timestamp.replace("Z", "+00:00"))
                if parsed.tzinfo is None:
                    parsed = parsed.replace(tzinfo=timezone.utc)
                time_key = parsed.timestamp()
            except ValueError:
                time_key = path.stat().st_mtime
        else:
            time_key = path.stat().st_mtime
        return (time_key, path.suffix.lower() == ".json", path.as_posix())

    return max(candidates, key=sort_key)


def oracle_snapshot(root, explicit_path=None):
    path = discover_oracle_report(root, explicit_path)
    if path is None:
        return None
    try:
        size = path.stat().st_size
        if size > MAX_REPORT_BYTES:
            raise StatusError(f"oracle report {path} exceeds {MAX_REPORT_BYTES} bytes")
        if path.suffix.lower() == ".json":
            payload = json.loads(path.read_text(encoding="utf-8"))
            summary = summarize_oracle_json(payload, str(path))
            timestamp = report_timestamp(payload)
        else:
            summary = "laporan Markdown; periksa file untuk rincian"
            timestamp = None
    except OSError as error:
        raise StatusError(f"cannot read oracle report {path}: {error}") from error
    except UnicodeDecodeError as error:
        raise StatusError(f"oracle report {path} is not UTF-8") from error
    except json.JSONDecodeError as error:
        raise StatusError(f"oracle report {path} is invalid JSON") from error
    try:
        shown_path = path.relative_to(root).as_posix()
    except ValueError:
        shown_path = path.name
    return {"path": shown_path, "summary": summary, "timestamp": timestamp}


def render_status(root, issues, generated_at=None, catalog_path=None, oracle_report=None):
    """Build the complete Indonesian status page without writing to disk."""
    snapshot = load_agent_snapshot(root)
    catalog = catalog_snapshot(root, catalog_path)
    oracle = oracle_snapshot(root, oracle_report)
    if generated_at is None:
        generated_at = datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")

    lines = [
        "<!-- Dihasilkan oleh scripts/status.sh; ubah sumber data, bukan laporan ini. -->",
        "# Status repositori StatForge",
        "",
        f"*Dibuat otomatis (UTC): {inline_code(generated_at)}*",
        "",
        "Ringkasan ini membaca `LEDGER.md` dan entri `JOURNAL.md` CORE, APP, dan",
        "PLATFORM dari worktree saat ini, serta Issue terbuka repository melalui",
        "GitHub CLI. Data oracle dan katalog hanya dicantumkan jika ekspor nyata",
        "tersedia; fixture tes tidak dihitung sebagai hasil produk.",
        "",
        "## Kemajuan agen",
        "",
    ]
    for item in snapshot:
        counts = item["ledger"]["counts"]
        active = [task for task in item["ledger"]["tasks"] if task["state"] == "IN_PROGRESS"]
        lines.append(
            f"- **{item['agent']}** — {counts['DONE']} DONE; "
            f"{counts['IN_PROGRESS']} IN_PROGRESS; {counts['BLOCKED_EXTERNAL']} "
            f"BLOCKED_EXTERNAL; {counts['TODO']} TODO ({sum(counts.values())} tugas)."
        )
        if active:
            for task in active:
                lines.append(
                    f"  - Aktif: {inline_code(task['id'])} — {inline_code(task['title'])}."
                )
        else:
            lines.append("  - Tugas aktif: tidak ada.")

    lines.extend(["", "## Catatan jurnal terbaru", ""])
    for item in snapshot:
        lines.append(f"- **{item['agent']}** — {inline_code(item['journal'])}.")

    lines.extend(["", "## Issue GitHub terbuka per label", ""])
    lines.extend(render_issues(issues))
    lines.extend(["", "## Verifikasi oracle terakhir", ""])
    if oracle is None:
        lines.extend(
            [
                f"- Belum ada laporan oracle di `{REPORT_DIRECTORY}/` pada worktree ini.",
                "- Dispatch workflow smoke atau kegagalan sebelum harness berjalan bukan",
                "  verifikasi numerik dan tidak dihitung sebagai hasil oracle.",
            ]
        )
    else:
        timestamp = inline_code(oracle["timestamp"]) if oracle["timestamp"] else "metadata waktu tidak tersedia"
        lines.extend(
            [
                f"- Laporan: {inline_code(oracle['path'])}.",
                f"- Waktu yang tercatat: {timestamp}.",
                f"- Ringkasan: {inline_code(oracle['summary'])}.",
            ]
        )

    lines.extend(["", "## Katalog metode", ""])
    if catalog is None:
        lines.extend(
            [
                "- Belum ada ekspor katalog A.7.4 yang dapat dibaca; jumlah `implemented`",
                "  dan `planned` belum diketahui, bukan `0 / 0`.",
                "- Fixture parser pada source set tes Android sengaja tidak dihitung sebagai",
                "  katalog produk.",
            ]
        )
    else:
        counts = catalog["counts"]
        shown_path = display_path(root, catalog["path"])
        lines.extend(
            [
                f"- Sumber: {inline_code(shown_path)}.",
                f"- `implemented`: {counts['implemented']}; `planned`: {counts['planned']}; "
                f"total: {catalog['total']}.",
            ]
        )

    lines.extend(
        [
            "",
            "## Batas interpretasi",
            "",
            "- `BLOCKED_EXTERNAL` tetap memerlukan bukti eksternal dan bukan tugas selesai.",
            "- Ringkasan ini tidak mengevaluasi Release Readiness Gate dan tidak menyatakan",
            "  bahwa proteksi branch sisi server atau `pull_request_target` telah diverifikasi.",
            "- Perbarui laporan dengan `./scripts/status.sh` setelah batas tugas; kegagalan",
            "  membaca GitHub Issues tidak menimpa snapshot yang sudah ada.",
        ]
    )
    if issues:
        lines.extend(["", "## Tautan Issue", ""])
        for issue in issues:
            lines.append(f"[#{issue['number']}]: {issue['url']}")
    lines.append("")
    return "\n".join(lines)

def generated_time_from_existing(text):
    match = re.search(r"^\*Dibuat otomatis \(UTC\): `([^`]+)`\*\s*$", text, re.MULTILINE)
    return match.group(1) if match else None


def write_atomic(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    mode = path.stat().st_mode & 0o777 if path.exists() else 0o644
    temporary_path = None
    try:
        with tempfile.NamedTemporaryFile(
            mode="w", encoding="utf-8", newline="\n", dir=path.parent,
            prefix=f".{path.name}.", suffix=".tmp", delete=False
        ) as temporary:
            temporary.write(content)
            temporary_path = Path(temporary.name)
        os.chmod(temporary_path, mode)
        os.replace(temporary_path, path)
    except OSError:
        if temporary_path is not None:
            temporary_path.unlink(missing_ok=True)
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="compare generated status with the saved file without writing",
    )
    parser.add_argument(
        "--issues-json",
        type=Path,
        help="use a local issue JSON snapshot instead of querying GitHub (testing only)",
    )
    parser.add_argument("--catalog-json", help="explicit A.7.4 catalog JSON path")
    parser.add_argument("--oracle-report", help="explicit latest oracle report path")
    parser.add_argument("--output", default="docs/STATUS.md", help="output path (default: docs/STATUS.md)")
    args = parser.parse_args(argv)

    output = resolve_relative(ROOT, args.output)
    output_label = display_path(ROOT, output)
    try:
        issues = load_issue_fixture(args.issues_json) if args.issues_json else fetch_open_issues()
        generated_at = None
        if args.check and output.is_file():
            generated_at = generated_time_from_existing(output.read_text(encoding="utf-8"))
        content = render_status(
            ROOT,
            issues,
            generated_at=generated_at,
            catalog_path=args.catalog_json,
            oracle_report=args.oracle_report,
        )
        if args.check:
            if not output.is_file() or output.read_text(encoding="utf-8") != content:
                print(f"{output_label} is stale; run ./scripts/status.sh", file=sys.stderr)
                return 1
            print(f"{output_label} matches the current status sources.")
            return 0
        write_atomic(output, content)
    except (StatusError, OSError) as error:
        print(f"status.sh: {error}", file=sys.stderr)
        return 2
    print(f"Updated {output_label}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
