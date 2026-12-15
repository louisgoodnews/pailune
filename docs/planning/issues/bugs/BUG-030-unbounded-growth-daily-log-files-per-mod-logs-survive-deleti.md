---
id: BUG-030
type: bug
title: "Unbounded growth: daily log files, per-mod logs survive deletion, events table."
status: fixed
resolution: fixed
severity: trivial
priority: low
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-007]
duplicate_of: null
references: [docs/audit.md#a-30]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-030: Unbounded growth: daily log files, per-mod logs survive deletion, events table.

## Summary

Unbounded growth: daily log files, per-mod logs survive deletion, `events` table.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-30 log files kept 14 days, journal trimmed to 20 000 events, deleted mods' logs retired.

## Notes

Legacy ID A-30 from docs/audit.md. Epic: EPIC-007.
