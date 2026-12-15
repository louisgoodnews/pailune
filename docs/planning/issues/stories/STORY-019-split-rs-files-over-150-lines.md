---
id: STORY-019
type: story
title: "Split .rs files over 150 lines"
status: in-progress
resolution: null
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

- [ ] No `.rs` file under `src/` or `tests/` is over 150 lines, including comments and tests.
- [ ] The public API of each module is unchanged, or any change is listed in the change's notes.
- [ ] The 104 "more than 150 lines" entries are removed from `scripts/source/baseline.txt`.
- [ ] `scripts/check.sh` passes.

## Resolution

In progress. The five split branches (group A, B, C1, C2, D) are merged on `integrate/story-019`
and build. Clippy and the 187 tests pass. The 150-line limit is met: no `.rs` file is over 150
lines, and the 104 "more than 150 lines" entries are gone from `scripts/source/baseline.txt`.

Open: `scripts/check.sh` still fails at the source check with 231 documentation problems. The split
made items visible that were nested in inline test modules or inline modules before, so they are
now top-level items in files. Owner decision needed: write `///` and docs pages for them now, or
record them as known problems until STORY-020, STORY-021 and STORY-022 move them.
Recording them in the baseline was not done, because the baseline must not hide new problems.

## Notes

- Split by purpose, not by size: a file is cut where a second purpose begins, and each part gets its
  own `//!` header in STORY-020.
- Tests that are moved out of a file are handled by STORY-022. Where a file is over the limit only
  because of its inline tests, split the tests first.
