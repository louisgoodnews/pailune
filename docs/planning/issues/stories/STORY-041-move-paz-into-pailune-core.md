---
id: STORY-041
type: story
title: "Move paz into pailune-core"
status: done
resolution: completed
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-039]
blocks: []
relates_to: [EPIC-023]
references: [docs/rules/rust.md]
duplicate_of: null
commits: [329bc08]
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-17
---
# STORY-041: Move paz into pailune-core

## Summary

`paz` depends only on `error` and itself, so it is a clean leaf. Move it into `crates/core`, fix visibility to `pub` with `///` docs, move its docs to `docs/src/pailune_core/paz`, and rewrite its baseline keys.

## Acceptance criteria

- [x] `paz` builds in `pailune-core` with its docs and baseline keys updated.
- [x] The ignored installed-game paz tests pass.
- [x] `scripts/check.sh` exits 0.

## Resolution

paz moved to `crates/core/src/paz` with its pure unit tests; `pub` items with `///` docs; docs in `docs/src/pailune_core/paz`; baseline_mut_self keys rewritten (5). The installed-game tests (12, all ignored) moved to `src/installed_tests/paz` in the bin and pass. `scripts/check.sh` exits 0.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
