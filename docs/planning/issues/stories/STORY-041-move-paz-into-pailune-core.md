---
id: STORY-041
type: story
title: "Move paz into pailune-core"
status: backlog
resolution: null
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-039]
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
# STORY-041: Move paz into pailune-core

## Summary

`paz` depends only on `error` and itself, so it is a clean leaf. Move it into `crates/core`, fix visibility to `pub` with `///` docs, move its docs to `docs/src/pailune_core/paz`, and rewrite its baseline keys.

## Acceptance criteria

- [ ] `paz` builds in `pailune-core` with its docs and baseline keys updated.
- [ ] The ignored installed-game paz tests pass.
- [ ] `scripts/check.sh` exits 0.

## Resolution

Not started.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
