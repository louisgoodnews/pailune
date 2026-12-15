---
id: BUG-019
type: bug
title: "Jobs: Exclusive jobs are not FIFO (std::sync::Mutex) and can block every worker"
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
references: [docs/audit.md#a-19]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-019: Jobs: Exclusive jobs are not FIFO (std::sync::Mutex) and can block every worker

## Summary

Exclusive jobs are not FIFO (`std::sync::Mutex`) and can block every worker; every toggle starts a full conflict analysis (no debounce).

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-19 FIFO lane for game-folder jobs; one conflict analysis in flight.

## Notes

Legacy ID A-19 from docs/audit.md. Epic: EPIC-002.
