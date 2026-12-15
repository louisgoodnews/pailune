---
id: BUG-020
type: bug
title: "DB: sync walks all mods inside BEGIN IMMEDIATE, so UI writes wait up to 10 s"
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
references: [docs/audit.md#a-20]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-020: DB: sync walks all mods inside BEGIN IMMEDIATE, so UI writes wait up to 10 s

## Summary

`sync` walks all mods inside `BEGIN IMMEDIATE`, so UI writes wait up to 10 s; one unreadable folder fails every import.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-20 Scan before the write transaction.

## Notes

Legacy ID A-20 from docs/audit.md. Epic: EPIC-002.
