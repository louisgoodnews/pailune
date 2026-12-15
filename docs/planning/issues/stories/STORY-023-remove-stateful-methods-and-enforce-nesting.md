---
id: STORY-023
type: story
title: "Remove stateful methods and enforce nesting depth"
status: backlog
resolution: null
priority: medium
epic: EPIC-018
milestone: null
blocked_by: [STORY-019]
blocks: []
relates_to: []
duplicate_of: null
references: [docs/rules/principles.md, docs/rules/rust.md, scripts/source/check_source.py]
commits: []
pull_requests: []
labels: [restructuring, rules]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-023: Remove stateful methods and enforce nesting depth

## Summary

Two principles have no check yet, so the code breaks them unnoticed:

- **No OOP (principle 4).** `impl` blocks must not hold or mutate state. 122 `&mut self` occurrences
  outside tests, in 28 files, are methods of that kind. Each becomes a free function that takes the
  data as an argument, and returns the new data.
- **Never nest (principle 1, principle 6).** Control blocks are at most two levels deep. No script
  measures this, so the first task is a checker: it counts the depth of `if`, `match`, `for`, `while`,
  `loop`, `unsafe` and block closures per function, using the parser rather than indentation.

## Acceptance criteria

- [ ] A checker in `scripts/source/` reports functions nested deeper than two control blocks, and
      `check.sh` runs it, with its tests.
- [ ] A checker reports `&mut self` methods outside tests, and `check.sh` runs it.
- [ ] No `&mut self` method remains, and no function nests deeper than two levels.
- [ ] Both checks are in `scripts/source/baseline.txt` only as entries that are removed by this story.
- [ ] `scripts/check.sh` passes.

## Resolution

Not started.

## Notes

- Add the checkers first, with a baseline of the current findings, so the rest of the work is measured.
  The checkers then join the source checker's ratchet, and the baseline can only shrink.
- Early returns and `let ... else` are the first tools for nesting. Extract a named function only when
  an early return does not reduce the depth.
- A checker is a script and falls under the 150-line rule too (ADR 0001).
