---
id: STORY-019
type: story
title: "Split .rs files over 150 lines"
status: done
resolution: completed
priority: high
epic: EPIC-018
milestone: null
blocked_by: []
blocks: [STORY-020, STORY-021, STORY-022, STORY-023]
relates_to: []
duplicate_of: null
references: [docs/rules/principles.md, docs/rules/rust.md, scripts/source/check_source.py]
commits: []
pull_requests: []
labels: [restructuring]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-019: Split .rs files over 150 lines

## Summary

104 `.rs` files are over the 150-line limit. The largest are `src/sdk/project.rs` (806 lines),
`src/savefile/edit.rs` (781) and `src/tests/ui.rs` (665). Each file is split into a module of files,
each with one purpose (principle 9, principle 10). Public paths stay the same, through `mod.rs`
re-exports, so callers do not change.

## Acceptance criteria

- [x] No `.rs` file under `src/` or `tests/` is over 150 lines, including comments and tests.
- [x] The public API of each module is unchanged, or any change is listed in the change's notes.
- [x] The 104 "more than 150 lines" entries are removed from `scripts/source/baseline.txt`.
- [x] `scripts/check.sh` passes.

## Resolution

Done. Every `.rs` file is at or under 150 lines. The five split branches (group A, B, C1, C2, D) are
merged on `integrate/story-019`. The 104 "more than 150 lines" entries are gone from
`scripts/source/baseline.txt`. The documentation problems the split exposed were cleared by the
STORY-020 and STORY-021 work. `scripts/check.sh` passes: fmt, clippy, 187 passing and 26 ignored
tests, planning, source, forum and agents lint.

## Notes

- Split by purpose, not by size: a file is cut where a second purpose begins, and each part gets its
  own `//!` header in STORY-020.
- Tests that are moved out of a file are handled by STORY-022. Where a file is over the limit only
  because of its inline tests, split the tests first.
