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
- [x] The Visual Creator has Save Project and Open Project actions that reopen a project after a restart.

## Resolution

Added `src/visual/project/`. `save_project` writes the existing `Graph` serde model to `graph.json` in a project folder, and `load_project` reads it back, so no second model exists. `save_project` refuses a project folder that is the staging folder or inside it, and it never writes into a staged mod. Tests in `src/visual/project/tests/` cover save, close and reopen with nodes, connections and parameters, re-saving, and the staging guard.

The Visual Creator now has Save Project and Open Project buttons. Save Project writes the graph to `projects/<title>/graph.json` under `DataPaths::projects` by calling the existing `save_project`. Open Project picks a folder with the `rfd` file dialog that the app already uses, starting in `projects`. It checks the folder with `ensure_outside_staging`, asks before replacing a graph with unsaved changes, and then calls `load_project`, which refuses a folder inside staging as well. No new dependency was added. Both actions run synchronously, because a project is one small JSON file and the dialog already blocks. Tests are in `src/ui/tests/creator_project.rs` (save, restart and reopen, unsaved-change tracking, staging refusal) and `src/visual/project/tests/` (folder naming, staging guard on open).

Left open: Save Project names the folder from the graph title, so two graphs with the same title share a folder and the second save replaces the first. There is no Save As. The dialog path is not covered by a test, because it needs a display. Save and Open are not in a job, so a very large graph would briefly block drawing.

## Notes

Main risk: Overwriting a staged mod. Keep projects in their own folder and use the existing staging write path.

Depends on: none

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
