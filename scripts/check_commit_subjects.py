#!/usr/bin/env python3
"""Check PR commit subjects without rewriting or hiding recorded legacy history."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys

from check_ownership import identify_agent, load_rules
from check_pr_title import valid_agent_title, valid_title

SHA = re.compile(r"^[0-9a-f]{40}$")
EXCEPTIONS_PATH = Path(".github/commit-subject-exceptions.json")
LEGACY_SUBJECTS = {
    "74fa73a56807f94c7285b09fd9c6d6cfdc6293e4": "style(platform): align structured checks with editorconfig",
    "714525bc3663687f5f7baa00896327164af82502": "style(platform): align event fixture indentation",
    "3846e1768615aa0fc5b2f35f39350cd3644a1928": "style(platform): align trusted guard test formatting",
    "ffe6ee213862174973aa5a56ff4d7f46141198ee": "docs(platform): link audit PR evidence",
    "58c03712d8c0197b0578ec558e79d269ada8cb91": "ci(platform): recognize statistical and Indonesian terms",
    "7c54d4819de285f3a98bbe5ca9cce76849c46a4d": "ci(platform): recognize Indonesian vocabulary in spelling checks",
}


def escape_message(value):
    return str(value).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")


def load_exceptions(path=EXCEPTIONS_PATH):
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(data, dict) or set(data) != {"exceptions"}:
        raise ValueError("commit subject exceptions must contain only an exceptions object")
    exceptions = data["exceptions"]
    if not isinstance(exceptions, dict):
        raise ValueError("commit subject exceptions must be an object")
    if set(exceptions) != set(LEGACY_SUBJECTS):
        raise ValueError("only the six documented Issue #50 legacy commits may be exempted")
    for commit, entry in exceptions.items():
        if not isinstance(commit, str) or not SHA.fullmatch(commit):
            raise ValueError("legacy exception must use a full commit SHA")
        if not isinstance(entry, dict) or entry.get("issue") != 50:
            raise ValueError(f"legacy exception {commit} must cite Issue #50")
        if entry.get("subject") != LEGACY_SUBJECTS[commit]:
            raise ValueError(f"legacy exception {commit} has an unexpected subject")
        if (not isinstance(entry.get("reason"), str)
                or not entry["reason"].strip()):
            raise ValueError(f"legacy exception {commit} needs a reason")
    return exceptions


def event_range(event):
    pr = event.get("pull_request")
    if pr:
        base = pr["base"]["sha"]
        head = pr["head"]["sha"]
        branch = pr["head"]["ref"]
    else:
        base = event.get("before", "")
        head = event.get("after", "")
        branch = None
    if not SHA.fullmatch(head) or (base and not SHA.fullmatch(base)):
        raise ValueError("event has invalid commit identifiers")
    if not base or set(base) == {"0"}:
        revision = head
    else:
        revision = f"{base}..{head}"
    return revision, branch


def commit_shas(revision):
    output = subprocess.check_output(
        ["git", "rev-list", "--no-merges", revision], text=True
    )
    return output.splitlines()


def commit_subject(commit):
    return subprocess.check_output(
        ["git", "show", "-s", "--format=%s", commit], text=True
    ).rstrip("\n")


def subject_problem(commit, subject, agent, exceptions):
    exception = exceptions.get(commit)
    if exception is not None:
        if agent != "platform":
            return "pre-policy exception is restricted to the PLATFORM branch"
        if subject != exception["subject"]:
            return "recorded legacy exception does not match commit subject"
        return None
    if not valid_title(subject):
        return "subject does not match the allowed Conventional Commit format"
    if agent and not valid_agent_title(subject, agent):
        return f"subject scope does not match registered agent {agent}"
    return None


def main():
    event_path = os.environ.get("GITHUB_EVENT_PATH")
    if not event_path:
        print("::error::GITHUB_EVENT_PATH is required to check commit subjects")
        return 1
    try:
        event = json.loads(Path(event_path).read_text(encoding="utf-8"))
        revision, branch = event_range(event)
        exceptions = load_exceptions()
        rules = load_rules(Path(".github/ownership.yml"))
        agent = identify_agent(branch, rules) if branch else None
        commits = commit_shas(revision)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"::error::Commit subject check could not read its trusted inputs: {escape_message(error)}")
        return 1

    failures = 0
    legacy = 0
    for commit in commits:
        try:
            subject = commit_subject(commit)
        except subprocess.CalledProcessError:
            print(f"::error::Could not read subject for commit {commit}")
            failures += 1
            continue
        problem = subject_problem(commit, subject, agent, exceptions)
        if problem:
            print(f"::error::Commit {commit} {problem}; use an allowed type(scope) and lowercase subject")
            failures += 1
        elif commit in exceptions:
            legacy += 1

    if failures:
        print(f"Commit subject policy: {failures} violation(s). Existing history was not rewritten.")
        return 1
    print(f"Commit subject policy: {len(commits)} commit(s) checked; {legacy} documented legacy exception(s).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
