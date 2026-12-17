---
id: EPIC-004
type: epic
title: "Nexus Mods integration"
status: done
resolution: completed
priority: high
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [BUG-004, BUG-012, BUG-013, BUG-016, BUG-023, BUG-024, GAP-005, GAP-006, GAP-007]
duplicate_of: null
references: [docs/roadmap.md, docs/audit.md, docs/board.md]
commits: []
pull_requests: []
labels: [legacy-import]
created: 2026-10-25
updated: 2026-12-17
---

# EPIC-004: Nexus Mods integration

## Summary

Audit findings on downloads, nxm links, update checks and rate limits. Remaining work: API registration (BUG-021).

## Acceptance criteria

- [x] The items linked to this epic are delivered or explicitly open.

## Resolution

Delivered. The download, nxm link, handler, update check, API key and rate-limit items are fixed (BUG-004, BUG-012, BUG-013, BUG-016, BUG-023, BUG-024; the rate-limit half of BUG-021 is in place).

Explicitly open, and not part of this epic's closure:

- BUG-021 (Nexus API registration before public release) sits under EPIC-017. It needs an owner action.
- Collections (BUG-017, GAP-002) sit under EPIC-006. Non-Nexus update sources and endorse (STORY-032, STORY-033) sit under EPIC-021.
- Test and UI gaps found in review: GAP-005 (timeouts and long downloads), GAP-006 (link forwarding and resume after a mirror switch), GAP-007 (unverified integrity is not shown in the UI).

## Notes

Imported from the legacy plans (docs/audit.md, docs/board.md, docs/roadmap.md).

Closed on 2026-12-17 by the owner's decision (DEC-025), after a read-only review by a research agent (AGT-007, forum entry 2026-12-17T14:16:22+01:00).
