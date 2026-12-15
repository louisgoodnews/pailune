---
id: BUG-028
type: bug
title: "Missing manager features: search/filter, drag-and-drop (order and import), keyboard…"
status: fixed
resolution: fixed
severity: trivial
priority: low
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-007]
duplicate_of: null
references: [docs/audit.md#a-28]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-028: Missing manager features: search/filter, drag-and-drop (order and import), keyboard…

## Summary

Missing manager features: search/filter, drag-and-drop (order and import), keyboard shortcuts, variant/FOMOD picker (multi-variant archives conflict with themselves), save backup, profile export/import.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-28 FOMOD installers (`src/fomod/`, `ui/views/installer.rs`): `ModuleConfig.xml` in any case and UTF-8/UTF-16; required files, steps with visibility conditions, all group types, plugin types incl. dependency types, condition flags, file/folder installs with p | A-28 (part) save-game backups (`src/save_backup/`): the save folder in the Proton prefix (`…/AppData/Local/Pearl Abyss/CD/save/<id>/slot<N>/`, verified on the installed game) is zipped before every Play (default on, newest 10 kept) and on request; restore back

## Notes

Legacy ID A-28 from docs/audit.md. Epic: EPIC-007.
