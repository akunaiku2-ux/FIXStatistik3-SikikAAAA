#!/usr/bin/env python3
"""Check tracked repository files for a small set of objective hygiene risks."""

import argparse
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

MAX_FILE_SIZE = 1_048_576
PRIVATE_KEY = re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----")
GITHUB_TOKEN = re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9_]{30,}|github_pat_[A-Za-z0-9_]{40,})\b")
AWS_ACCESS_KEY = re.compile(r"(?<![A-Z0-9])(?:AKIA|ASIA)[A-Z0-9]{16}(?![A-Z0-9])")
SLACK_TOKEN = re.compile(r"\bxox[baprs]-[A-Za-z0-9-]{20,}\b")
SECRET_PATTERNS = (PRIVATE_KEY, GITHUB_TOKEN, AWS_ACCESS_KEY, SLACK_TOKEN)
BINARY_SECRET_PATTERNS = tuple(re.compile(pattern.pattern.encode("ascii")) for pattern in SECRET_PATTERNS)
TODO_COMMENT = re.compile(r"(?:#|//|/\*|<!--)\s*(?:TODO|FIXME)\b", re.IGNORECASE)
ISSUE_REF = re.compile(r"(?:#\d+|https://github\.com/[^/\s]+/[^/\s]+/issues/\d+)")
EMOJI = re.compile("[\U0001f1e6-\U0001f1ff\U0001f300-\U0001faff\u2600-\u27bf]")


def annotation(path, message, line=None):
    # GitHub Actions workflow-command properties need extra escaping for : and ,.
    def escape_data(value):
        return str(value).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")

    file_property = escape_data(path).replace(":", "%3A").replace(",", "%2C")
    line_property = f",line={line}" if line is not None else ""
    return f"::error file={file_property}{line_property}::{escape_data(message)}"


def path_issues(path, size):
    parts = PurePosixPath(path).parts
    issues = []
    if path.endswith((".orig", ".bak")) or any(part in ("temp", "misc", "old") for part in parts):
        issues.append("backup or scratch path is tracked")
    if size > MAX_FILE_SIZE:
        issues.append(f"tracked file exceeds {MAX_FILE_SIZE} bytes")
    return issues


def text_issues(path, text):
    issues = []
    for number, line in enumerate(text.splitlines(), 1):
        if any(pattern.search(line) for pattern in SECRET_PATTERNS):
            issues.append((number, "possible secret; investigate without posting its value"))
        if TODO_COMMENT.search(line) and not ISSUE_REF.search(line):
            issues.append((number, "TODO or FIXME comment lacks an issue reference"))
        if EMOJI.search(line):
            issues.append((number, "emoji in tracked text"))
    return issues


def binary_secret_issues(data):
    return [
        (number, "possible secret; investigate without posting its value")
        for number, line in enumerate(data.split(b"\n"), 1)
        if any(pattern.search(line) for pattern in BINARY_SECRET_PATTERNS)
    ]


def commit_issues(message):
    return ["emoji in commit message"] if EMOJI.search(message) else []


def event_commit_issues():
    event_path = os.environ.get("GITHUB_EVENT_PATH")
    if not event_path:
        raise RuntimeError("GITHUB_EVENT_PATH is required to check commits")
    event = json.loads(Path(event_path).read_text(encoding="utf-8"))
    if "pull_request" in event:
        base, head = event["pull_request"]["base"]["sha"], event["pull_request"]["head"]["sha"]
    else:
        base, head = event["before"], event["after"]
    if not re.fullmatch(r"[0-9a-f]{40}", base) or not re.fullmatch(r"[0-9a-f]{40}", head):
        raise ValueError("event has invalid commit identifiers")
    revision = head if set(base) == {"0"} else f"{base}..{head}"
    commits = subprocess.check_output(["git", "rev-list", "--no-merges", revision], text=True).splitlines()
    problems = []
    for commit in commits:
        message = subprocess.check_output(["git", "show", "-s", "--format=%B", commit], text=True)
        if commit_issues(message):
            problems.append(commit)
    return problems


def tracked_files():
    output = subprocess.check_output(["git", "ls-files", "-z"])
    return [os.fsdecode(path) for path in output.split(b"\0") if path]


def main(skip_commit_scan=False):
    count = 0
    for name in tracked_files():
        path = Path(name)
        if not path.is_file() or path.is_symlink():
            continue
        data = path.read_bytes()
        for problem in path_issues(name, len(data)):
            print(annotation(name, problem))
            count += 1
        try:
            text = data.decode("utf-8") if b"\0" not in data else None
        except UnicodeDecodeError:
            text = None
        findings = binary_secret_issues(data) if text is None else text_issues(name, text)
        for line, problem in findings:
            print(annotation(name, problem, line=line))
            count += 1
    if skip_commit_scan:
        print("Commit-message scan skipped in local mode.")
    else:
        for commit in event_commit_issues():
            print(f"::error::Commit {commit} has an emoji in its message")
            count += 1
    if count:
        print(f"Repository hygiene: {count} issue(s); open an issue for other agents' paths.")
        return 1
    print("Repository hygiene: no checked violations found.")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--skip-commit-scan",
        action="store_true",
        help="scan tracked files locally without a GitHub event payload",
    )
    sys.exit(main(skip_commit_scan=parser.parse_args().skip_commit_scan))
