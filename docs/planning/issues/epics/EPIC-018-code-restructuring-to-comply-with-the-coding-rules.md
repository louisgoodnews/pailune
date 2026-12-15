---
id: EPIC-018
type: epic
title: "Code restructuring to comply with the coding rules"
status: in-progress
resolution: null
priority: high
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-001]
duplicate_of: null
references: [docs/rules/principles.md, docs/rules/rust.md, docs/rules/documentation.md, docs/rules/testing.md, scripts/source/baseline.txt, docs/decisions/DEC-017-adopt-agentic-starter-template.md]
commits: []
pull_requests: []
labels: [restructuring, rules]
created: 2026-12-15
updated: 2026-12-15
---

# EPIC-018: Code restructuring to comply with the coding rules

## Summary

The code predates the coding rules in `docs/rules/`. Measured on 2026-12-15, the source tree breaks
them in five areas. This epic restructures the code so that every rule is met, and then makes the
checks enforce them, so the code cannot drift back.

Measured gaps (counts from `scripts/source/baseline.txt` and grep over `src/`):

| Rule | Gap | Count |
|------|-----|-------|
| `.rs` file at most 150 lines (principle 9) | files over the limit | 104 |
| Every top-level item has a `///` comment (documentation) | items without one | 121 |
| Every top-level item has a `docs/src` page (documentation) | items without a page | 1267 |
| Every `.rs` file has a `//!` header (documentation) | files without one | 13 |
| Tests in the module's `tests/` directory, no inline tests (rust, testing) | files with inline `#[cfg(test)]` | 81 |
| Structs hold data; no `&mut self` methods (principle 4) | occurrences outside tests, in 28 files | 122 |
| At most two control blocks deep (principle 1) | candidate lines, estimated by indentation | 331 |

The nesting count is an estimate. No checker measures nesting yet, so STORY-023 adds one first.

## Acceptance criteria

- [ ] STORY-019 is done: no `.rs` file is over 150 lines.
- [ ] STORY-020 is done: every top-level item has a `///` comment, and every file has a `//!` header.
- [ ] STORY-021 is done: every top-level item has a page under `docs/src/`.
- [ ] STORY-022 is done: tests live in each module's `tests/` directory, and no inline `#[cfg(test)]` remains.
- [ ] STORY-023 is done: no stateful `&mut self` methods remain, nesting is at most two control blocks deep, and both are checked by a script.
- [ ] `scripts/source/baseline.txt` contains no entries, and `scripts/check.sh` passes without it.

## Resolution

In progress. STORY-019 has its 150-line split merged; STORY-020 and STORY-021 have the items
exposed by the split documented, and their pre-existing baseline entries are still open; STORY-022
(test move) is in progress; STORY-023 is not started.

## Notes

- Order: STORY-019 (splitting) first, because later stories move code between files. STORY-020 and
  STORY-021 follow the split, so each page documents the file it now lives in.
- The baseline may only shrink. Each story removes its own entries from `baseline.txt`. A story that
  needs to add an entry needs a recorded decision.
- The rules themselves do not change here. A rule that proves wrong in practice is changed through a
  decision record, not by editing the code around it.
- Standard crates (`cli`, `logging`, `debugging`) are a rule deviation under DEC-017, not part of this
  epic. They stay under EPIC-001 until decided.
