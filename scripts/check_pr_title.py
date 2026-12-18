#!/usr/bin/env python3
"""Require a Conventional Commit-style pull request title."""

import json
import os
from pathlib import Path
import re
import sys

TITLE = re.compile(r"^[a-z][a-z0-9-]*(?:\([a-zA-Z0-9._/-]+\))?!?: [^\s].*[^\s]$|^[a-z][a-z0-9-]*(?:\([a-zA-Z0-9._/-]+\))?!?: [^\s]$")


def valid_title(title):
    return bool(TITLE.fullmatch(title))


def main():
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    if not valid_title(event["pull_request"]["title"]):
        print("::error::PR title must follow Conventional Commits, e.g. fix(core): handle missing value")
        return 1
    print("PR title follows Conventional Commits.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
