#!/usr/bin/env python3
"""Enforce agent-owned paths and commit trailers for pull requests."""

import fnmatch
import json
import os
from pathlib import Path, PurePosixPath
import subprocess
import sys


def load_rules(path):
    # JSON is a subset of YAML; using it avoids a runtime dependency on PyYAML.
    return json.loads(path.read_text(encoding="utf-8"))


def identify_agent(branch, rules):
    override = rules["branch_overrides"].get(branch)
    if override:
        return override
    for prefix, agent in rules["branch_prefixes"].items():
        if branch.startswith(prefix):
            return agent
    return None


def matches(path, pattern):
    if pattern.endswith("/**"):
        prefix = pattern[:-3]
        return path == prefix or path.startswith(prefix + "/")
    return fnmatch.fnmatchcase(path, pattern)


def allowed(agent, path, rules):
    parts = PurePosixPath(path).parts
    if not parts or path.startswith("/") or any(part in (".", "..") for part in path.split("/")):
        return False
    spec = rules["agents"][agent]
    return any(matches(path, p) for p in spec["allow"]) and not any(
        matches(path, p) for p in spec["deny"]
    )


def valid_trailer(message, agent):
    lines = message.rstrip().splitlines()
    # Arena appends co-author trailers after the agent trailer to every commit.
    while lines and (not lines[-1].strip() or lines[-1].startswith("Co-authored-by: ")):
        lines.pop()
    return bool(lines) and lines[-1] == f"Agent: {agent}"


def display_path(path):
    """Render an untrusted path so newlines cannot forge a log entry."""
    return repr(path)


def git(*args):
    return subprocess.check_output(["git", *args])


def main():
    rules = load_rules(Path(".github/ownership.yml"))
    event_path = os.environ.get("GITHUB_EVENT_PATH")
    if not event_path:
        print("::error::GITHUB_EVENT_PATH is required")
        return 1
    event = json.loads(Path(event_path).read_text(encoding="utf-8"))
    if "pull_request" not in event:
        print("Ownership guard requires a pull request event.")
        return 1
    pr = event["pull_request"]
    branch = pr["head"]["ref"]
    agent = identify_agent(branch, rules)
    if agent is None:
        print(f"Branch {branch!r} has no registered agent identity; ownership guard does not apply.")
        return 0

    base, head = pr["base"]["sha"], pr["head"]["sha"]
    changed = git("diff", "--name-only", "--no-renames", "-z", f"{base}...{head}")
    paths = [os.fsdecode(p) for p in changed.split(b"\0") if p]
    violations = [path for path in paths if not allowed(agent, path, rules)]
    commits = git("rev-list", "--no-merges", f"{base}..{head}").decode().splitlines()
    invalid = [commit for commit in commits if not valid_trailer(
        git("show", "-s", "--format=%B", commit).decode("utf-8", errors="replace"), agent
    )]
    if violations or invalid:
        for path in violations:
            print(f"::error::{agent} cannot change {display_path(path)}; open an issue for the owning agent.")
        for commit in invalid:
            print(f"::error::commit {commit} must end with Agent: {agent}.")
        return 1
    print(f"Ownership OK: {agent}, {len(paths)} paths and {len(commits)} commits checked.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
