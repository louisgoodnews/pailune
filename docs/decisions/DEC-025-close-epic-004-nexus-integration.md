# DEC-025: Close EPIC-004, Nexus Mods integration

- **Status:** accepted
- **Date:** 2026-12-17
- **Decided by:** project owner
- **Research:** forum entry 2026-12-17T14:16:22+01:00 (AGT-007, read-only review)
- **Items affected:** EPIC-004, BUG-004, BUG-012, BUG-013, BUG-016, BUG-021, BUG-023, BUG-024, GAP-005, GAP-006, GAP-007
- **ADR:** none

## Question

Can EPIC-004 be closed? Its criterion is that the items linked to it are delivered or explicitly open.

## Options

1. Keep it open until BUG-021 (API registration) is done.
2. Close it now, and move each remaining item to the epic that owns it.

## Decision

Option 2. EPIC-004 is closed. Its linked bugs are fixed. BUG-021 stays open under EPIC-017, and the
collection and update-source work stays under EPIC-006 and EPIC-021. The review found three gaps,
recorded as GAP-005 (timeouts), GAP-006 (forwarding and mirror-switch resume) and GAP-007
(unverified integrity in the UI). They are linked to EPIC-004.

## Rationale

The only item the epic names, BUG-021, needs an owner action that no agent can take, and the
release gate is the right place for it. Keeping the epic open would not make any of its code work
move forward.

## Consequences

EPIC-004 no longer appears in the open work. The three new gaps are the remaining Nexus work
under this area.
