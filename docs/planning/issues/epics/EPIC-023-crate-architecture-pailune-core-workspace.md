---
id: EPIC-023
type: epic
title: "Crate architecture: pailune-core workspace"
status: backlog
resolution: null
priority: medium
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-018, EPIC-001]
references: [docs/rules/rust.md, docs/rules/principles.md, docs/decisions/DEC-017-adopt-agentic-starter-template.md]
duplicate_of: null
commits: []
pull_requests: []
labels: [architecture, crates]
created: 2026-12-15
updated: 2026-12-15
---
# EPIC-023: Crate architecture: pailune-core workspace

## Summary

`docs/rules/rust.md:81` requires three standard crates under `crates/`, and principles say to split a module into a crate when it has its own dependencies or could be reused. DEC-017 accepts one crate as a recorded deviation. This epic moves the dependency-free core (error, paz, tables, patch, visual) into a `pailune-core` library crate and leaves UI, CLI and MCP in the binary. The `logging`, `debugging` and `cli` crates are deferred until their cycles are broken.

## Acceptance criteria

- [ ] Stories 038 to 042 are done and their criteria are met.
- [ ] `docs/src/pailune_core/` holds the moved item pages, and the baseline keys match the new paths.
- [ ] `scripts/check.sh` exits 0 with no new baseline entries.

## Resolution

Not started.

## Notes

Strategy from the crate research (2026-12-15): option (b), a workspace with a core library. `tables` and `patch` form a cycle that must be broken first (`src/patch/mod.rs:57`, `src/tables/records.rs:5`). `db` and `logging` also form a cycle, so `crates/logging` is deferred. Stories: STORY-038, STORY-039, STORY-040, STORY-041, STORY-042.
