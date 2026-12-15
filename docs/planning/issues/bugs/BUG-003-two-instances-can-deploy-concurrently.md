---
id: BUG-003
type: bug
title: "Two instances can deploy concurrently"
status: fixed
resolution: fixed
severity: critical
priority: critical
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/audit.md#a-03]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-003: Two instances can deploy concurrently

## Summary

The PID check compares `/proc/PID/exe` with `current_exe()`. After a rebuild or upgrade the running binary reads `… (deleted)` (verified), so the next start or `nxm://` link opens a second GUI. Check-then-write is also racy. Each process has its own game lock.

## Acceptance criteria

- [x] hold an exclusive `flock` for the whole process lifetime, and hand off through atomic spool files.

## Resolution

Delivered, recorded in docs/board.md: A-03 `flock` single-instance lock; atomic request spool; second start focuses.

## Notes

Legacy ID A-03 from docs/audit.md. Epic: EPIC-002.
