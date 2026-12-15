---
id: STORY-040
type: story
title: "Break the tables and patch cycle"
status: backlog
resolution: null
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-038]
blocks: []
relates_to: [EPIC-023]
references: [docs/rules/rust.md]
duplicate_of: null
commits: []
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-15
---
# STORY-040: Break the tables and patch cycle

## Summary

`tables` and `patch` depend on each other: `tables` uses `patch` in 14 places and `patch` uses `tables` in 6 (`src/patch/mod.rs:57` uses `Intent`). Move `Intent` and the shared table access into a neutral module so `patch` no longer reaches into `tables`, except in tests.

## Acceptance criteria

- [ ] `src/patch` has no `crate::tables` use outside its tests.
- [ ] `src/tables` has no `crate::patch` use outside its tests.
- [ ] The full test suite and the ignored installed-game tests pass unchanged.

## Resolution

Not started.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
