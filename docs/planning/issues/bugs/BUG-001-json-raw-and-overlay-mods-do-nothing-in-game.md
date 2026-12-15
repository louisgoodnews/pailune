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

## Progress (2026-12-15, agent investigation)

The audit's symptoms no longer reproduce in code:
- RAW mods (`Wrapper/files/0012/...` + `manifest.json`) classify as RAW, not EMPTY. Covered by the new `mod_engine::tests::formats` probes (`src/mod_engine/tests/formats.rs`), together with flat RAW layout, JSON byte patch (JSON), and overlay group plus `meta/` (OVERLAY, nothing linked to `bin64`).
- JSON byte patches are not linked into `bin64/mods`: `mod_engine/plan/paths.rs` returns no link target for `JsonPatch`; they go through `overlay/patches`.

The live blocker on the installed game (Steam app 3321460, read-only probes):
- `meta/0.papgt` is in the current layout (no checksum header, 64-byte trailer). `paz/papgt.rs` `serialize` refuses it (`0.papgt uses the current game layout ...`), and `overlay/build/build.rs:106` calls it. Every deploy with RAW, JSON or text-patch content therefore fails before anything is linked. The ignored dry runs `dry_run_against_the_installed_game` and `json_dry_run_against_the_installed_game` fail on this. This is the same root as BUG-034, which deliberately leaves the writer unfinished.
- Writing the current layout needs the meaning of the 64-byte trailer and the current PAMT/PATHC forms, neither of which is known. Not implemented; not verified in-game.

Status stays open. Next step: research and implement the current-layout PAPGT/PAMT writer (BUG-034 follow-up), then verify in-game.
