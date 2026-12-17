---
id: STORY-038
type: story
title: "Add the pailune-core workspace skeleton"
status: done
resolution: completed
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-023]
references: [docs/rules/rust.md]
duplicate_of: null
commits: [722d182]
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-17
---
# STORY-038: Add the pailune-core workspace skeleton

## Summary

Add a `[workspace]` to Cargo.toml with an empty `crates/core` member named `pailune-core`, and `#![forbid(unsafe_code)]` in its lib.rs. The bin depends on it by path. Confirm with grep that no `unsafe` exists in the moved modules first.

## Acceptance criteria

- [x] `crates/core` builds as a workspace member with `#![forbid(unsafe_code)]`.
- [x] The bin still builds and the full test suite passes.
- [x] `scripts/check.sh` exits 0; the source checker reads the crate name `pailune-core`.

## Resolution

Not started.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
