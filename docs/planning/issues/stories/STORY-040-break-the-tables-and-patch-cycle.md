---
id: STORY-040
type: story
title: "Break the tables and patch cycle"
status: in-progress
resolution: null
priority: medium
epic: EPIC-023
milestone: MS-001
blocked_by: [STORY-038]
blocks: []
relates_to: [EPIC-023]
references: [docs/rules/rust.md]
duplicate_of: null
commits: [e6e943b, b05e943, 3867a96]
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-17
---
# STORY-040: Break the tables and patch cycle

## Summary

`tables` and `patch` depend on each other: `tables` uses `patch` in 14 places and `patch` uses `tables` in 6 (`src/patch/mod.rs:57` uses `Intent`). Move `Intent` and the shared table access into a neutral module so `patch` no longer reaches into `tables`, except in tests.

## Acceptance criteria

- [x] `src/patch` has no `crate::tables` use outside its tests.
- [x] `src/tables` has no `crate::patch` use outside its tests.
- [ ] The full test suite and the ignored installed-game tests pass unchanged. The full suite passes (`scripts/check.sh` exits 0). Of the ignored installed-game tests, 22 pass and `tables::tests::dropset::shipped_dropsetinfo_layout_resolves_and_modifies_rates_and_amounts` fails. It fails the same way on `main`: its layout is not in the shipped registry, as `docs/research/table-layouts.md` records.

## Resolution

Implemented on `claude/story-040-break-cycle`: the shared change model, format-3 intent types, hex notation and table index moved to a neutral `src/formats/` module that neither `patch` nor `tables` is required to depend on. `patch` reaches the game's tables only through the `formats::source::TableSource` trait, which `tables::GameTables` implements. The format-3 JSON reader moved into `patch::parse::format3`. Stays in backlog until the ignored dropset test is resolved and the branch is merged.

## Notes

Part of EPIC-023 (crate strategy, 2026-12-15).
