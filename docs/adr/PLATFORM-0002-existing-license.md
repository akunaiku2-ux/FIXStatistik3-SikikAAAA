# ADR PLATFORM-0002: existing project license

Date: 2026-12-18
Status: proposed

## Context

The repository already contains a GNU GPL version 3 license. The shared
Charter A.9 specifies Apache-2.0 except when a license already exists;
the P-003 table in B.12 mentions Apache-2.0 without that exception. A.9
takes precedence over B.12.

## Decision

Retain the existing `LICENSE` unchanged; do not assume authority to relicense
existing material. The project's license and the separate A.9 restriction on
licenses of dependencies linked into the APK must both be respected. No legal
conclusion about third-party components is made by this record.

## Consequences

Future dependency and distribution reviews must consider the existing license
and any applicable obligations. A license change would require appropriate
rights and a separate decision, not an automated replacement of `LICENSE`.
