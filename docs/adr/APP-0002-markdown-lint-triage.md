# APP-0002: Markdown lint triage boundaries

- Status: Accepted for APP triage
- Date: 2026-12-18
- Task: A-009.1
- Audience: APP implementers and PLATFORM CI maintainers
- Repository policy: Pending PLATFORM Issue #39

## Context

Issue #35 reports Markdown findings in APP-owned documents and explicitly
prohibits reformatting verbatim agent master prompts. PR #28 owns the proposed
repository lint workflow. Its inspected snapshots applied default rules to
every tracked Markdown file and provided no configuration or exclusions.

The read-only baseline was captured at
`67a6046d6a9b50d0d011fe6e001e2c8b3cc8634d`
before activation PR #38. It used the PR #28 lockfile and `markdownlint-cli`
0.50.1. APP will not treat that baseline as approval for every default rule.

## Decision

1. Fix unambiguous structure findings in mutable APP-owned documents. Six
    section-qualified headings in the Orion study remove four MD024 findings
    without changing the study evidence, design decisions, or license notices.
2. Preserve every agent master prompt byte-for-byte. Preserve all existing
    JOURNAL entries and append new evidence only.
3. Defer MD013 line length, MD034 bare URLs, and MD060 table pipe style until
    PLATFORM confirms the repository policy. This ADR neither waives those rules
    nor declares every reported line invalid.
4. Use Issue #39 to request explicit treatment of protected documents and the
    remaining style rules. APP must not edit PLATFORM workflow or configuration.

## Evidence

### Baseline

- Default lint returned `xargs` status 123 with 2,433 findings in 26 files.
- APP-owned paths accounted for 1,586 findings in that baseline.
- The largest groups were MD013, MD034, and MD060. Four MD024 findings occurred
  in `docs/design/references/orion-store.md`.
- These counts describe the baseline only; they are not a current-pass claim.

### Approaches attempted

1. Inspected Issue #35 and multiple PR #28 snapshots, including `488282b` and
    `74fa73a`; no protected-document policy was present.
2. Reproduced the default result locally with the locked linter and parsed every
    output line into a path/rule baseline.
3. Ran `--fix` only on copies. It resolved 52 sampled MD034/MD060 findings but
    left 104 MD013 findings, so automatic fixing was insufficient.
4. Ran scoped lint with MD013/MD034/MD060 disabled and the required `--`
    separator. It isolated exactly four MD024 findings.
5. Tested section-qualified headings on a copy; scoped lint then passed. Also
    tested `MD024.siblings_only=true` as a separate repository-policy option.
6. Tested an external ignore file for master prompts and JOURNAL files. It
    excluded them without edits but left 1,346 findings elsewhere. Installing
    that policy requires PLATFORM-owned configuration or workflow changes.

### Candidate verification

- Scoped lint passed for 12 mutable APP documents with only MD013/MD034/MD060
  disabled. The new ADR and appended-document probes passed default lint.
- Full candidate lint retained failures but changed from 2,437 findings at
  pre-implementation `ccfbfb1` to 2,433: the only delta was four removed Orion
  MD024 findings.
- Six ownership tests and five platform-setup tests passed locally. Protected
  hashes, append-only prefixes, and the unchanged `android-app/` tree were
  audited separately.

## Consequences

- The Orion heading edit is a narrow structural fix, not a mass reformatting.
- New APP documentation is written to avoid adding default-lint findings.
- A-009.1 cannot be marked DONE until the repository rule policy is confirmed
  and the applicable checks can be rerun on merged `main` evidence.
- Issue #35 remains open. Issue #39 records the external PLATFORM dependency.
- No full-repository lint pass, Android build, or A-010 work is claimed here.
