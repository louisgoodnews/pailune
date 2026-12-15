# DEC-017: Adopt the agentic-starter-for-rust template, with recorded deviations

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner, who requested the alignment
- **Research:** the template itself (`agentic-starter-for-rust`, kept locally) and the gap analysis
  in EPIC-001. No separate research agent was used for this decision.
- **Items affected:** [EPIC-001](../planning/issues/epics/EPIC-001-align-with-agentic-starter-template.md)
- **ADR:** [0001](../adr/0001-adopt-agentic-starter-process.md)

## Question

Should Pailune adopt the agentic-starter process, structure and checks, and if so, how should
it handle the parts of the template that do not fit the current code?

## Options

1. **Adopt in full and fix the code first.** Clean, but blocks all other work for an unknown time.
2. **Adopt the structure and checks now, with a baseline for known gaps.** Every gap is listed and
   counted, and the list can only shrink.
3. **Keep the existing process.** No change, and no check on the rules.

## Decision

Option 2.

## Deviations, recorded

- **Default branch `main`.** The template assumes `main`. The repository used `master` until
  2026-12-15, when it was renamed to match the template.
- **One crate.** The template requires three standard crates under `crates/`. Pailune is one crate;
  its `cli` and `logging` are modules (`src/cli/`, `src/logging/`). Creating the crates is an EPIC-001
  criterion, not dropped.
- **Line limit transition.** `CONTRIBUTING.md` said 250 lines. The rule is now 150. The 105 `.rs`
  files over 150 lines are baseline entries.
- **Baseline for the source checker.** `scripts/source/baseline.txt` lists every known problem:
  line limits, missing `///` comments and missing `docs/src/` pages. New problems fail the check.
  The checker was also changed to ignore `local/` and `projects/`, which are not tracked.
- **Legacy plans.** `docs/roadmap.md`, `docs/board.md`, `docs/priority-list.md` and `docs/audit.md`
  keep their IDs until they are imported.

## Rationale

Option 1 would stop feature work for an unbounded time. Option 3 leaves the rules unenforced. The
baseline makes every deviation visible and counted, and the checks run in CI from the first commit.

## Consequences

- `scripts/check.sh` must be run before a report of done work, and it reports real results.
- The baseline is a debt list. Adding a line to it requires a decision recorded here.
