---
id: STORY-026
type: story
title: "In-place version rollback UI"
status: backlog
resolution: null
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: [STORY-028]
relates_to: [EPIC-003]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-026: In-place version rollback UI

## Summary

The in-place route records version snapshots, but only the vanilla revert is wired. Let the user roll back to version N.

## Acceptance criteria

- [ ] The user can pick an earlier version and restore it.
- [ ] The base snapshot and the journal are kept.
- [ ] The restore runs as an exclusive job and asks for confirmation first.

## Resolution

Not started.

## Notes

Main risk: Restoring archive indexes incorrectly. Confirm first, and run as an exclusive job.

Depends on: The in-place route (DEC-014).

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
