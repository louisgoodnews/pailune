---
id: STORY-024
type: story
title: "Reopen and save creator projects"
status: backlog
resolution: null
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: [STORY-028]
relates_to: [STORY-025]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-024: Reopen and save creator projects

## Summary

Work in the Visual Creator is lost on restart and cannot be edited later. Round-trip the graph through graph.json in a separate project folder.

## Acceptance criteria

- [ ] A saved graph reopens with the same nodes, connections and parameters.
- [ ] Saving never overwrites a staged mod.
- [ ] A test covers save, close and reopen.

## Resolution

Not started.

## Notes

Main risk: Overwriting a staged mod. Keep projects in their own folder and use the existing staging write path.

Depends on: none

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
