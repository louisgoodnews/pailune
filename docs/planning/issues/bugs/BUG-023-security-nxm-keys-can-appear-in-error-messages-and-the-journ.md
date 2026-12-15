---
id: BUG-023
type: bug
title: "Security: nxm keys can appear in error messages and the journal"
status: fixed
resolution: fixed
severity: minor
priority: medium
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/audit.md#a-23]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-023: Security: nxm keys can appear in error messages and the journal

## Summary

`nxm` keys can appear in error messages and the journal; an existing key file keeps its old mode; `Client` derives `Debug` (latent API-key leak).

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-23 Key redaction, query encoding, private key file, redacted `Debug`.

## Notes

Legacy ID A-23 from docs/audit.md. Epic: EPIC-004.
