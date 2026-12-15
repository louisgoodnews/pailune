---
id: STORY-042
type: story
title: "Move tables, patch and visual into pailune-core"
status: backlog
resolution: null
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-040, STORY-041]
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
# STORY-042: Move tables, patch and visual into pailune-core

## Summary

After the cycle is broken, move `tables`, `patch` and `visual::graph` (and `visual`, which depends only on `tables` and `error`) into `crates/core`. Move their tests with them. Rewrite the 19 visual and 10 mut-self baseline keys by hand; never run `--update-baseline`, so the list cannot grow.

## Acceptance criteria

- [ ] `tables`, `patch` and `visual` live in `pailune-core` with their tests.
- [ ] Their docs and baseline keys point at `docs/src/pailune_core/`, and no baseline entry is added.
- [ ] The full test suite and the ignored installed-game tests pass.
- [ ] `scripts/check.sh` exits 0.

## Resolution

Not started.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
