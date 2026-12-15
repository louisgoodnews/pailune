# DEC-023: Keep Windows, macOS and Steam Deck deferred

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner
- **Research:** [docs/research/owner-decisions-2026-12-15.md](../research/owner-decisions-2026-12-15.md) (recommendation adopted)
- **Items affected:** EPIC-014, STORY-008, STORY-036
- **ADR:** none

## Question

Should the Windows, macOS and Steam Deck work stay deferred while there is no hardware?

## Options

Keep it deferred, and do the zero-hardware steps now.

## Decision

Keep deferred. Now: state in the docs that the CI matrix only compiles, mark CI artifacts as not tested in game, and document Deck as Linux via Proton, untested on Deck. Whether the CI test step gates is the owner's call and is not changed here.

## Rationale

Real testing needs hardware the owner does not have, and the docs should not imply otherwise.

## Consequences

STORY-036 records the documentation work. B-08 stays open.
