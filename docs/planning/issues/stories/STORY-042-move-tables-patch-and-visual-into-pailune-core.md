---
id: STORY-042
type: story
title: "Move tables, patch and visual into pailune-core"
status: done
resolution: completed
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-040, STORY-041]
blocks: []
relates_to: [EPIC-023]
references: [docs/rules/rust.md]
duplicate_of: null
commits: [1e400f0]
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-17
---
# STORY-042: Move tables, patch and visual into pailune-core

## Summary

After the cycle is broken, move `tables`, `patch` and `visual::graph` (and `visual`, which depends only on `tables` and `error`) into `crates/core`. Move their tests with them. Rewrite the 19 visual and 10 mut-self baseline keys by hand; never run `--update-baseline`, so the list cannot grow.

## Acceptance criteria

- [x] `tables`, `patch` and `visual` live in `pailune-core` with their tests.
- [x] Their docs and baseline keys point at `docs/src/pailune_core/`, and no baseline entry is added.
- [x] The full test suite and the ignored installed-game tests pass.
- [x] `scripts/check.sh` exits 0.

## Resolution

`formats`, `tables`, `patch` (non-test code and pure tests) and `visual` moved to `crates/core/src`; `src/formats` is gone and `main.rs` re-exports them with `pub use pailune_core::X;`. Docs moved to `docs/src/pailune_core/`; `data/table-layouts.json` moved to `crates/core/data/` because `tables::registry` includes it. Two patch tests stayed in the bin under `src/installed_tests/patch/`: `machine` (ignored, reads the game) and `xml_e2e` (not ignored, but uses the bin's `mod_engine`, `jobs`, `db` and `overlay`). Three installed paz tests called test-only helpers; they now call `tables::layouts` and `patch::apply::apply_over` directly. Baseline: `baseline.txt` 905 keys (19 visual keys rewritten), `baseline_mut_self.txt` 86 keys (2 visual keys rewritten); none added or removed. `scripts/check.sh` exits 0; 22 ignored installed-game tests pass.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
