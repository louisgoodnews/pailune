---
id: STORY-039
type: story
title: "Move error into pailune-core"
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
# STORY-039: Move error into pailune-core

## Summary

Move `src/error.rs` into `crates/core`, re-export it from the bin's main.rs so `crate::error` paths still work, and move its docs to `docs/src/pailune_core/`. Rewrite its 3 baseline keys.

## Acceptance criteria

- [x] `error` lives in `pailune-core` and the bin re-exports it.
- [x] Its docs page and baseline keys point at `docs/src/pailune_core/`.
- [x] `scripts/check.sh` exits 0.

## Resolution

Not started.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
