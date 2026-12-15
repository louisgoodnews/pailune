---
id: BUG-001
type: bug
title: "JSON, RAW and overlay mods do nothing in-game"
status: open
resolution: null
severity: critical
priority: critical
story: null
task: null
milestone: MS-002
blocked_by: []
blocks: []
relates_to: [EPIC-003]
duplicate_of: null
references: [docs/audit.md#a-01]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-001: JSON, RAW and overlay mods do nothing in-game

## Summary

Crimson Desert loads content only from PAZ archives indexed by `meta/0.papgt` / `0.pathc`. Checked against the mods in the most-revised Crimson Desert collection ('Crimson QOL', revision 12): - **JSON mods** (e.g. `MEGA_STACKS_999999.json`) are byte patches. DMM injects them into PAZ entries (log: `PAZ inject`, `PAPGT_REBUILD`, `PATHC_WRITE`). Pailune links them into `bin64/mods`, which nothing reads. - **RAW mods** ship `files/<group>/<virtual path>` plus `manifest.json` (e.g. `Better_Radial_Menus/files/0012/ui/...`). Pailune classifies them as `EMPTY`. - **Overlay mods** that ship `00NN/` and their own `meta/0.papgt` collide with each other (both take the same group number) and break after every game update (stale CRCs). - **ASI mods** are the only format that works.

## Acceptance criteria

- [ ] a PAZ pipeline. Read PAMT, decompress/decrypt entries, apply JSON patches and RAW files, write a Pailune-owned overlay group, and generate `0.papgt`/`0.pathc`. The generated files are still deployed as symlinks with `.bak` originals. Until this exists, mark unsupported formats clearly in the UI.

## Resolution

Open: data-table record inserts are not done (GAP-001). Format 2/3 patches, textures, XML/HTML patches, the archive pipeline and in-game tests 1–4 are done.

## Notes

Legacy ID A-01 from docs/audit.md. Epic: EPIC-003.
