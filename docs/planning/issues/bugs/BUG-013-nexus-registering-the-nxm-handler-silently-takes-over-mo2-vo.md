---
id: BUG-013
type: bug
title: "Nexus: Registering the nxm handler silently takes over MO2/Vortex links"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/audit.md#a-13]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-013: Nexus: Registering the nxm handler silently takes over MO2/Vortex links

## Summary

Registering the nxm handler silently takes over MO2/Vortex links; links for other games are then dropped. `Exec` quoting is not per spec.

## Acceptance criteria

- [x] Remember the previous handler, forward foreign domains to it, escape `Exec`.

## Resolution

Delivered, recorded in docs/board.md: A-13 Previous nxm handler remembered; foreign links forwarded; Exec escaped.

## Notes

Legacy ID A-13 from docs/audit.md. Epic: EPIC-004.
