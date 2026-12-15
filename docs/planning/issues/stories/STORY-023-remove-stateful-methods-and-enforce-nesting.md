---
id: STORY-023
type: story
title: "Remove stateful methods and enforce nesting depth"
status: in-progress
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

- [x] A checker in `scripts/source/` reports functions nested deeper than two control blocks, and
      `check.sh` runs it, with its tests.
- [x] A checker reports `&mut self` methods outside tests, and `check.sh` runs it.
- [ ] No `&mut self` method remains, and no function nests deeper than two levels.
- [x] Both checks are in `scripts/source/baseline.txt` only as entries that are removed by this story.
      (Kept in `baseline_nesting.txt` and `baseline_mut_self.txt`, see Resolution.)
- [ ] `scripts/check.sh` passes.

## Resolution

Checkers done (no production code changed). Refactor criteria stay open.

**Checkers**
- `scripts/source/rust_tokens.py`: tokenizer (standard library only). No Rust parser is in the
  standard library, so a token stream tracks brackets, keywords and closure bars. Comments, nested
  block comments, strings, raw strings, chars and lifetimes are handled. Indentation is not used.
- `scripts/source/check_nesting.py`: counts `if`, `match`, `for`, `while`, `loop`, `unsafe` and
  closure block bodies per function, and reports a function deeper than 2. `else if` is not nested,
  `impl ... for` and `for<'a>` are not loops, and a nested `fn` item starts its own count.
- `scripts/source/check_mut_self.py`: reports each `fn` whose first parameter is `&mut self` (or
  `&'a mut self`), outside `tests` directories.
- `scripts/source/known_problems.py`: baseline handling shared by both. `check_source.py` is unchanged.
- Tests: `test_rust_tokens.py`, `test_check_nesting.py`, `test_check_mut_self.py`,
  `test_known_problems.py`. Both checks run in `scripts/check.sh` and `scripts/check.ps1`.

**Baseline.** The two checks use their own files, `scripts/source/baseline_nesting.txt` and
`scripts/source/baseline_mut_self.txt`, not `baseline.txt`. A shared file would make `check_source.py`
report the new keys as fixed. These entries are the current debt, recorded as the one allowed
exception so that the refactor can remove them. New problems still fail. Keys carry no line numbers.

**Counts at this commit (measured by the checkers):**
- Nesting violations: 90 functions in 85 files (`baseline_nesting.txt`, 90 entries).
- `&mut self` methods outside tests: 111 in 55 files (`baseline_mut_self.txt`, 111 entries).
  The raw count of `&mut self` text outside tests is 127 lines. The 16 extra are uses such as
  `&mut self.field`, not signatures. The earlier figure of 122 in 28 files is not reproduced.

## Notes

- Add the checkers first, with a baseline of the current findings, so the rest of the work is measured.
  The checkers then join the source checker's ratchet, and the baseline can only shrink.
- Early returns and `let ... else` are the first tools for nesting. Extract a named function only when
  an early return does not reduce the depth.
- A checker is a script and falls under the 150-line rule too (ADR 0001).
