---
id: GAP-005
type: gap
title: "Nexus downloads: no tests for timeouts and long downloads"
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

# GAP-005: Nexus downloads: no tests for timeouts and long downloads

## Summary

The API agent has a 30 s global timeout (src/nexus/api/client.rs:48-49). The download agent has no global timeout and a 60 s per-read timeout (src/nexus/api/agent.rs:26-31). No test covers a download that takes longer than 30 s, which is the case BUG-004 fixed.

## Acceptance criteria

- [ ] A test covers a download that runs longer than 30 s and succeeds, and a test covers a stalled read that times out.

## Resolution

Not closed.

## Notes

Found by the EPIC-004 review (AGT-007, 2026-12-17). Read-only; the tests were not run in that review.
