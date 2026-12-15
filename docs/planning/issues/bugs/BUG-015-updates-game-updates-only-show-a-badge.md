---
id: BUG-015
type: bug
title: "Updates: Game updates only show a badge"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-005]
duplicate_of: null
references: [docs/audit.md#a-15]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-015: Updates: Game updates only show a badge

## Summary

Game updates only show a badge. Steam 'verify' may write through deployed symlinks into staged files.

## Acceptance criteria

- [x] Check `0.paver` at start and before Apply; guided 'unlink → verify → re-snapshot'.

## Resolution

Delivered, recorded in docs/board.md: A-15 Apply blocked after a game update; guided unlink → Steam verify → refresh backup.

## Notes

Legacy ID A-15 from docs/audit.md. Epic: EPIC-005.
