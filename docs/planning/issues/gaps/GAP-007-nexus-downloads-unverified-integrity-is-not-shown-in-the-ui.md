---
id: GAP-007
type: gap
title: "Nexus downloads: unverified integrity is not shown in the UI"
status: open
resolution: null
priority: medium
area: nexus
epic: EPIC-004
story: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/planning/issues/epics/EPIC-004-nexus-mods-integration.md]
commits: []
pull_requests: []
labels: [review]
created: 2026-12-17
updated: 2026-12-17
---

# GAP-007: Nexus downloads: unverified integrity is not shown in the UI

## Summary

Downloads whose hash cannot be checked get Integrity::Unverified (src/nexus/download/verify.rs:16-17). The UI does not check or show this state, so the user cannot tell a verified file from an unverified one.

## Acceptance criteria

- [ ] The UI shows the integrity state of a downloaded file, and an unverified file is marked as such before it is applied.

## Resolution

Not closed.

## Notes

Found by the EPIC-004 review (AGT-007, 2026-12-17). Read-only review.
