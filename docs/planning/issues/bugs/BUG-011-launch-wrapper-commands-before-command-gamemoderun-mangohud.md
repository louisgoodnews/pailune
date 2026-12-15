---
id: BUG-011
type: bug
title: "Launch: Wrapper commands before %command% (gamemoderun, mangohud) are passed to the game as…"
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
references: [docs/audit.md#a-11]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-011: Launch: Wrapper commands before %command% (gamemoderun, mangohud) are passed to the game as…

## Summary

Wrapper commands before `%command%` (`gamemoderun`, `mangohud`) are passed to the game as arguments.

## Acceptance criteria

- [x] Keep a wrapper prefix; reject wrappers on the Steam CLI path.

## Resolution

Delivered, recorded in docs/board.md: A-11 Wrapper commands (`gamemoderun %command%`).

## Notes

Legacy ID A-11 from docs/audit.md. Epic: EPIC-005.
