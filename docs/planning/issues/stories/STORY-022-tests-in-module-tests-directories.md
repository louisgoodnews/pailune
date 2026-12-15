---
id: STORY-022
type: story
title: "Move tests into each module's tests/ directory"
status: done
resolution: completed
priority: high
epic: EPIC-018
milestone: null
blocked_by: [STORY-019]
blocks: []
relates_to: []
duplicate_of: null
references: [docs/rules/rust.md, docs/rules/testing.md, docs/rules/principles.md]
commits: []
pull_requests: []
labels: [restructuring, tests]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-022: Move tests into each module's tests/ directory

## Summary

The rules put unit tests in a `tests/` subdirectory of each module, and forbid inline
`#[cfg(test)] mod tests` blocks. The code does not: 81 files have inline tests (95 blocks), 16 files are
named `tests.rs`, and most test code lives in `src/tests/` (21 files), which is one flat folder for the
whole application. Each test moves beside the module it covers.

## Acceptance criteria

- [x] No `#[cfg(test)]` block remains in a source file outside a `tests/` directory.
- [x] Each module has a `tests/` subdirectory with its unit tests; `src/tests/` is split by module and removed.
- [x] Integration tests stay in the crate's root `tests/` directory.
- [x] The test count does not drop: `cargo test` reports at least the 187 passing tests and the 26 ignored ones.
- [x] `scripts/check.sh` passes.

## Resolution

Done. The module tests are in each module's `tests/` directory: 30 `tests.rs` files, 40 inline
`mod tests { … }` blocks, and the `machine` and `export_tests` blocks. `src/tests/` is split by module
and removed. Shared helpers live with their module (`mod_engine::tests`, `jobs::tests`, `ui::tests`,
`overlay::tests`, `overlay::patches::tests`).

No `#[cfg(test)]` block remains outside a `tests/` directory. The 36 test-only `use` lines are removed,
and test-only items (`save`, `sync`, `Client::new`, `TEST_LOCK`, `apply`, `reencrypt`, `NullJournal`)
moved into their module's `tests/`. Private production items that tests need are re-exported with
`pub(crate)` from the owning `tests` module, never from production code. Integration tests stay in the
crate-root `tests/` directory. The test count is unchanged: 187 passing, 26 ignored. The 27 baseline
entries this change fixed are removed. `scripts/check.sh` passes.

## Notes

- Tests that need a real game or network stay `#[ignore]`d, as the testing rules require.
- Moving tests is a mechanical change. Compare the test count before and after, and keep the fixtures
  under `src/tests/` only if they are shared; move any shared fixture to a `tests/` support module.
