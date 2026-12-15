---
id: STORY-030
type: story
title: "Game-update layout report"
status: done
resolution: completed
priority: medium
epic: EPIC-020
milestone: MS-006
blocked_by: []
blocks: [STORY-035]
relates_to: [EPIC-003]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-030: Game-update layout report

## Summary

After a game patch, users do not know which table mods still apply. Report which layouts still match the installed build.

## Acceptance criteria

- [x] The report lists each table layout and whether it still matches.
- [x] The report is read-only; it never deploys.
- [x] A wrong verdict is covered by a test.

## Resolution

Delivered as a read-only report over the existing layout matcher.

- `src/tables/layout_report/` judges each shipped layout in `data/table-layouts.json` with `tables::verify`, the same check format-3 changes use, so the report cannot disagree with it. A table that cannot be read from the archive is `unreadable`; a layout that does not decode the table is `mismatch`, with the reason.
- The report is exposed read-only as the `layout-report` CLI command and the `layout_report` MCP tool.
- Tests in `src/tables/layout_report/tests/verdicts.rs` cover a matching table, a truncated body and an unreadable index as wrong-verdict cases, and the report over all layouts.

Left open: the report checks each layout against the installed build only. It does not detect the update itself, nor check the layouts against a second build, which the update detection of the dependency would supply.

## Notes

Main risk: A wrong verdict. Report only, never deploy.

Depends on: The table verification and update detection.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
