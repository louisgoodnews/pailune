---
id: BUG-018
type: bug
title: "Startup: DB failure panics with no dialog"
status: fixed
resolution: fixed
severity: minor
priority: medium
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/audit.md#a-18]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-018: Startup: DB failure panics with no dialog

## Summary

DB failure panics with no dialog; a sync failure shows an empty list as 'Ready'; an invalid `config.toml` falls back to defaults and the next Save overwrites it.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-18 Invalid `config.toml` kept aside; database errors get a window; rescan errors shown.

## Notes

Legacy ID A-18 from docs/audit.md. Epic: EPIC-002.
