#!/usr/bin/env python3
"""Validate PR titles and commit subjects against A.5.5."""

import json
import os
from pathlib import Path
import re
import sys

from check_ownership import identify_agent, load_rules

TYPE = r"(?:feat|fix|perf|refactor|test|docs|build|ci|chore|revert)"
SCOPE = r"(?:core|app|platform)(?:/[a-z0-9]+(?:-[a-z0-9]+)*)*"
TITLE = re.compile(rf"^(?P<type>{TYPE})\((?P<scope>{SCOPE})\)(?:!)?: (?P<subject>[^\r\n]+)$")


def parse_title(title):
    match = TITLE.fullmatch(title)
    if not match:
        return None
    subject = match.group("subject")
    if subject != subject.strip() or subject != subject.lower() or subject.endswith("."):
        return None
    if not subject or not subject[0].isalpha():
        return None
    return match


def valid_title(title):
    return parse_title(title) is not None


def valid_agent_title(title, agent):
    match = parse_title(title)
    return bool(match and match.group("scope").split("/", 1)[0] == agent)


def main():
    event_path = os.environ.get("GITHUB_EVENT_PATH")
    if not event_path:
        print("::error::GITHUB_EVENT_PATH is required to validate the PR title")
        return 1
    event = json.loads(Path(event_path).read_text(encoding="utf-8"))
    pr = event.get("pull_request")
    if not pr:
        print("::error::Pull request event payload is required")
        return 1
    title = pr.get("title", "")
    if not valid_title(title):
        print("::error::PR title must use an allowed Conventional Commit type, scope, and lowercase subject")
        return 1
    agent = identify_agent(pr["head"]["ref"], load_rules(Path(".github/ownership.yml")))
    if agent and not valid_agent_title(title, agent):
        print(f"::error::Agent PR title must use the registered {agent} scope")
        return 1
    print("PR title follows the Conventional Commit policy.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
