#!/usr/bin/env python3
"""Check tracked repository files for a small set of objective hygiene risks."""

import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

MAX_FILE_SIZE = 1_048_576
PRIVATE_KEY = re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----")
GITHUB_TOKEN = re.compile(r"\bgh[pousr]_[A-Za-z0-9_]{30,}\b")
TODO_COMMENT = re.compile(r"(?:#|//|/\*|<!--)\s*TODO\b", re.IGNORECASE)
ISSUE_REF = re.compile(r"(?:#\d+|https://github\.com/[^/\s]+/[^/\s]+/issues/\d+)")
EMOJI = re.compile("[\U0001f300-\U0001faff\u2600-\u27bf]")


def path_issues(path, size):
    parts = PurePosixPath(path).parts
    issues = []
    if path.endswith((".orig", ".bak")) or any(part in ("temp", "misc") for part in parts):
        issues.append("backup or scratch path is tracked")
    if size > MAX_FILE_SIZE:
        issues.append(f"tracked file exceeds {MAX_FILE_SIZE} bytes")
    return issues


def text_issues(path, text):
    issues = []
    for number, line in enumerate(text.splitlines(), 1):
        if PRIVATE_KEY.search(line) or GITHUB_TOKEN.search(line):
            issues.append((number, "possible secret; investigate without posting its value"))
        if TODO_COMMENT.search(line) and not ISSUE_REF.search(line):
            issues.append((number, "TODO comment lacks an issue reference"))
        if path.lower().endswith(".md") and EMOJI.search(line):
            issues.append((number, "emoji in Markdown"))
    return issues


def tracked_files():
    output = subprocess.check_output(["git", "ls-files", "-z"])
    return [os.fsdecode(path) for path in output.split(b"\0") if path]


def main():
    count = 0
    for name in tracked_files():
        path = Path(name)
        if not path.is_file() or path.is_symlink():
            continue
        data = path.read_bytes()
        for problem in path_issues(name, len(data)):
            print(f"::error file={name}::{problem}")
            count += 1
        if b"\0" in data:
            continue
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            continue
        for line, problem in text_issues(name, text):
            print(f"::error file={name},line={line}::{problem}")
            count += 1
    if count:
        print(f"Repository hygiene: {count} issue(s); open an issue for other agents' paths.")
        return 1
    print("Repository hygiene: no checked violations found.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
