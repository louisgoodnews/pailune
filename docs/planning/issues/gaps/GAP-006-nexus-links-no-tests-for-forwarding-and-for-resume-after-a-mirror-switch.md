---
id: GAP-006
type: gap
title: "Nexus links: no tests for forwarding and for resume after a mirror switch"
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

# GAP-006: Nexus links: no tests for forwarding and for resume after a mirror switch

## Summary

Foreign nxm links are forwarded to the previous handler (src/nexus/handler/forward.rs:11-28), and the Exec value is escaped (exec.rs:4-13). The only handler test is the Exec round trip (src/nexus/handler/tests/mod.rs:25). Download resume is tested for an interrupted download, but not for a resume that switches to another mirror (src/nexus/download/fetch.rs:21-68).

## Acceptance criteria

- [ ] Tests cover forwarding of a link for another game, and a resumed download that continues on a different mirror and still passes the MD5 check.

## Resolution

Not closed.

## Notes

Found by the EPIC-004 review (AGT-007, 2026-12-17). Read-only; the tests were not run in that review. macOS handler support is unsupported (handler/mod.rs:5-8) and is tracked under EPIC-014.
