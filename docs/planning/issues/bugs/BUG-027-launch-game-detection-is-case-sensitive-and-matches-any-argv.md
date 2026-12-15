---
id: BUG-027
type: bug
title: "Launch: Game detection is case-sensitive and matches any argv (false positives when an editor…"
status: fixed
resolution: fixed
severity: minor
priority: medium
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-005]
duplicate_of: null
references: [docs/audit.md#a-27]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-027: Launch: Game detection is case-sensitive and matches any argv (false positives when an editor…

## Summary

Game detection is case-sensitive and matches any argv (false positives when an editor has the exe open); xdg-open fallback drops arguments; children are never reaped (zombies).

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-27 argv[0] game detection; children reaped; URL fallback keeps arguments.

## Notes

Legacy ID A-27 from docs/audit.md. Epic: EPIC-005.
