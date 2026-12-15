---
id: EPIC-001
type: epic
title: "Align Pailune with the agentic-starter-for-rust template"
status: in-progress
resolution: null
priority: high
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-018]
duplicate_of: null
references: [docs/decisions/README.md, docs/adr/0001-adopt-agentic-starter-process.md, docs/rules/README.md, WELCOME.md, WORKFLOW.md, scripts/source/baseline.txt]
commits: []
pull_requests: []
labels: [process, documentation]
created: 2026-12-15
updated: 2026-12-15
---

# EPIC-001: Align Pailune with the agentic-starter-for-rust template

## Summary

Pailune adopts the process, folder structure and documentation of the `agentic-starter-for-rust`
template: rules, a planning tree with generated views, decision records, an agent contract, and
checks that run in one script. The first part (structure, documentation and checks) lands now. The
rest is a measured ratchet: the source checker's baseline lists every known gap, and the list may
only shrink.

## Acceptance criteria

- [x] Template folders exist: `docs/rules/`, `docs/agents/`, `docs/planning/`, `docs/decisions/`, `docs/adr/`, `docs/prompts/`, `docs/templates/`, `docs/guides/`, `scripts/`.
- [x] `WELCOME.md` and `WORKFLOW.md` describe Pailune's process, with `main` as the default branch.
- [x] `scripts/check.sh` runs format, clippy, tests, planning, source and agent checks.
- [x] The source checker has a baseline. New violations fail; fixed ones must leave the baseline.
- [x] Pailune's existing decisions (D-01 … D-16) are split into `docs/decisions/` files, and the old `docs/decisions.md` points there.
- [x] The adoption is recorded as ADR 0001 and DEC-017, with the deviations listed below.
- [x] Existing audit, board and roadmap items are imported into `docs/planning/`: audit findings as bugs, owner requests as stories, phases as milestones and epics, open remainders as gaps.
- [ ] Every `.rs` file is at most 150 lines. Tracked by EPIC-018 (STORY-019).
- [ ] Every top-level item has a `///` comment. Tracked by EPIC-018 (STORY-020).
- [ ] Every top-level item has a page under `docs/src/`. Tracked by EPIC-018 (STORY-021).
- [ ] Tests live in per-module `tests/` directories instead of `src/tests/` and `tests.rs` files. Tracked by EPIC-018 (STORY-022).
- [ ] Standard crates `cli`, `logging` and `debugging` exist as crates, or DEC-017 is superseded.

## Resolution

Not closed. The structure, documentation and checks are in place. The open criteria are tracked by
the source baseline in `scripts/source/baseline.txt`, which currently lists 1492 known problems.

## Notes

- Deviations from the template, recorded in DEC-017:
  - Default branch is `main`. The repository used `master` until 2026-12-15, when it was renamed.
  - Pailune is one crate. `cli` and `logging` are modules (`src/cli/`, `src/logging/`).
  - The legacy plans keep their A-xx, B-xx and D-xx IDs as history. The planning items carry them as the legacy ID in their notes.
  - Board conflict: `docs/priority-list.md` says in-game tests 2–4 are pending, while `docs/board.md` marks batch 1 (tests 1–4) confirmed in game. The board is treated as current.
- `projects/` (untracked) and `local/` (git-ignored) are outside the repository checks.
- The research input for phases 20+ is in `docs/research/roadmap-expansion-phase-20-plus.md`. Its proposals are not yet planning items.
