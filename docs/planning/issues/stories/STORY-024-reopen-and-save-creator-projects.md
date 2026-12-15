---
id: STORY-024
type: story
title: "Reopen and save creator projects"
status: done
resolution: completed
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

- [x] A saved graph reopens with the same nodes, connections and parameters.
- [x] Saving never overwrites a staged mod.
- [x] A test covers save, close and reopen.

## Resolution

Added `src/visual/project/`. `save_project` writes the existing `Graph` serde model to `graph.json` in a project folder, and `load_project` reads it back, so no second model exists. `save_project` refuses a project folder that is the staging folder or inside it, and it never writes into a staged mod. Tests in `src/visual/project/tests/` cover save, close and reopen with nodes, connections and parameters, re-saving, and the staging guard.

Left open: the Visual Creator UI has no Save or Open action yet, so a graph is not reopened from the app's own project folder after a restart. The library path is complete. Wiring the actions to a `projects` folder in `DataPaths` is a follow-up.

## Notes

Main risk: Overwriting a staged mod. Keep projects in their own folder and use the existing staging write path.

Depends on: none

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
