#!/usr/bin/env python3
"""Require a Conventional Commit-style pull request title."""

import json
import os
from pathlib import Path
import re
import sys

from check_ownership import identify_agent, load_rules

TITLE = re.compile(r"^[a-z][a-z0-9-]*(?:\([a-zA-Z0-9._/-]+\))?!?: [^\s].*[^\s]$|^[a-z][a-z0-9-]*(?:\([a-zA-Z0-9._/-]+\))?!?: [^\s]$")


def valid_title(title):
    return bool(TITLE.fullmatch(title))


AGENT_TITLE = re.compile(
    r"^(feat|fix|perf|refactor|test|docs|build|ci|chore|revert)"
    r"\((core|app|platform)(?:/[a-z0-9-]+)*\)!?: ([a-z][^\n]*[^\s.]|[a-z])$"
)


def valid_agent_title(title, agent):
    match = AGENT_TITLE.fullmatch(title)
    return bool(match and match.group(2) == agent)


def main():
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    pr = event["pull_request"]
    if not valid_title(pr["title"]):
        print("::error::PR title must follow Conventional Commits, e.g. fix(core): handle missing value")
        return 1
    rules = load_rules(Path(".github/ownership.yml"))
    agent = identify_agent(pr["head"]["ref"], rules)
    if agent and not valid_agent_title(pr["title"], agent):
        print(f"::error::Agent PR title must use an allowed type, scope {agent}, and a lowercase subject")
        return 1
    print("PR title follows Conventional Commits and the registered agent policy.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
