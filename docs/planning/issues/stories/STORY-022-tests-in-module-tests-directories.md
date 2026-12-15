---
id: STORY-022
type: story
title: "Move tests into each module's tests/ directory"
status: in-progress
resolution: null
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

- [ ] No `#[cfg(test)]` block remains in a source file outside a `tests/` directory.
- [ ] Each module has a `tests/` subdirectory with its unit tests; `src/tests/` is split by module and removed.
- [ ] Integration tests stay in the crate's root `tests/` directory.
- [ ] The test count does not drop: `cargo test` reports at least the 187 passing tests and the 26 ignored ones.
- [ ] `scripts/check.sh` passes.

## Resolution

In progress. Done:
- The module tests are moved to each module's `tests/` directory: 30 `tests.rs` files, 40 inline
  `mod tests { … }` blocks, and the `machine` and `export_tests` blocks.
- `src/tests/` is split by module and removed. Shared helpers now live with their module:
  `fixture`, `write` and `enabled_registry` in `mod_engine::tests`, `wait_all` in `jobs::tests`,
  `app` and `settle` in `ui::tests`, and the overlay and JSON fixtures in `overlay::tests` and
  `overlay::patches::tests`. Deployment, crash and screen tests keep their directory structure.
- Test count is unchanged: 187 passing, 26 ignored. Clippy is clean.

Still open:
- About 36 `use` lines and a few items are test-only but still sit in production files, gated with
  `#[cfg(test)]`: for example `sync` in `mod_engine/registry/merge.rs`, the `TEST_LOCK` static in
  `nexus/limits.rs`, and `new`/`save`/`reencrypt` helpers. Removing the gate breaks about 118 test
  references, so these move in a separate change that rewrites the test imports.
- `tests/` at the crate root holds only `fixtures/`. Integration tests are not checked yet.

`scripts/check.sh` still fails on 192 documentation problems in non-test code (STORY-020 and
STORY-021).

## Notes

- Tests that need a real game or network stay `#[ignore]`d, as the testing rules require.
- Moving tests is a mechanical change. Compare the test count before and after, and keep the fixtures
  under `src/tests/` only if they are shared; move any shared fixture to a `tests/` support module.
