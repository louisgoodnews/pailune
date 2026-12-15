# ADR 0001: Adopt the agentic-starter-for-rust process, structure and checks

- **Status:** accepted by the project owner on 2026-12-15.
- **Decision record:** [DEC-017](../decisions/DEC-017-adopt-agentic-starter-template.md)

## Context

Pailune grew without a written process: rules lived in `CONTRIBUTING.md`, plans in four hand-kept
files (`roadmap`, `board`, `priority-list`, `audit`), and decisions in one long file. The
`agentic-starter-for-rust` template defines the same concerns as checked, repository-resident
rules, so that people and agents can plan, decide and verify work the same way.

## Decision

- Adopt the template's folder structure, rules, planning tree, decision and ADR formats, agent
  contract, and the `scripts/check.sh` check runner.
- Keep the checks standard-library Python plus `cargo`, as the template does.
- Where the code does not yet meet a rule, record the gap in a baseline rather than weaken the rule
  or disable the check. The baseline may only shrink.
- Record the deviations listed in DEC-017 instead of changing the template rules silently.

## Consequences

- A fresh clone can plan, decide and check work with no service beyond the Rust toolchain and Python 3.
- The source checker reports 1492 known problems in `scripts/source/baseline.txt`. Reducing them is
  the work of [EPIC-001](../planning/issues/epics/EPIC-001-align-with-agentic-starter-template.md).
- Contributors must read `WELCOME.md` and `WORKFLOW.md` before branching. The old `CONTRIBUTING.md`
  line limit of 250 is replaced by the template's 150, with the baseline as the transition.
- The existing hand-kept plans stay in place until they are imported into `docs/planning/`.
