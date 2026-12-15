# DEC-021: Add an optional requires list to modinfo.json, warn only

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner
- **Research:** [docs/research/owner-decisions-2026-12-15.md](../research/owner-decisions-2026-12-15.md) (recommendation adopted)
- **Items affected:** STORY-029, EPIC-020, DEC-008
- **ADR:** none

## Question

How should mods declare requirements such as a base mod or an ASI loader?

## Options

(a) An optional `requires` list of plain strings in `modinfo.json`, warn on missing items. (b) Adopt Thunderstore dependency strings. (c) Adopt the Nexus collection schema.

## Decision

Option (a). Add an optional `requires` array of plain strings, which are a mod title or a Nexus mod ID. A missing item produces a warning and never blocks. Unify the two writers into one function. Do not adopt (b) or (c) for now.

## Rationale

The readers already ignore unknown keys, so the change is additive. Thunderstore's automatic installation would conflict with DEC-008, and the Nexus requirements format is not verified.

## Consequences

STORY-029 may start. Revisit (b) only if a Thunderstore import is planned.
