# DEC-022: Order the next creator table families

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner
- **Research:** [docs/research/owner-decisions-2026-12-15.md](../research/owner-decisions-2026-12-15.md) (recommendation adopted)
- **Items affected:** STORY-035, GAP-004, EPIC-022
- **ADR:** none

## Question

Which data-table families should the Visual Creator support next?

## Options

Ranked by verified layout, byte risk, existing templates and usefulness, one per release.

## Decision

wantedinfo first, then breakableobjectinfo, aidialogtypeinfo and gameplayvariableinfo. Each release adds one table, and each table needs an in-game test (the A-01 method) before it ships. Skip localstringinfo, charactergroupinfo, gimmickeventtableinfo, and tables whose fields are only inferred.

## Rationale

wantedinfo has a template and a node already, so the byte risk is lowest. The usefulness ranking is a judgement, not verified.

## Consequences

STORY-035 is ordered by this list. GAP-004 must be closed first so the layout count is reliable.
