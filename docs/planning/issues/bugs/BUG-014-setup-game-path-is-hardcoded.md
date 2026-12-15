---
id: BUG-014
type: bug
title: "Setup: Game path is hardcoded"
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
references: [docs/audit.md#a-14]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-014: Setup: Game path is hardcoded

## Summary

Game path is hardcoded; no Steam library detection (`libraryfolders.vdf`, `appmanifest_3321460.acf`), no first-run wizard (the spec required asking).

## Acceptance criteria

- [x] Auto-detect the game, plus a setup wizard when it isn't found.

## Resolution

Delivered, recorded in docs/board.md: A-14 Steam library detection (native/Flatpak/Snap) + first-run setup dialog; hardcoded path removed.

## Notes

Legacy ID A-14 from docs/audit.md. Epic: EPIC-005.
