---
id: BUG-034
type: bug
title: "Game index format changed: PAPGT and name tries do not parse"
status: in-progress
resolution: null
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/paz-format.md]
commits: []
pull_requests: []
labels: [format, papgt, pamt]
created: 2026-12-15
updated: 2026-12-15
---

# BUG-034: Game index format changed: PAPGT and name tries do not parse

## Summary

The installed game writes `meta/0.papgt` without the 12-byte checksum header and writes
`0.pamt` name and folder tries as LEB128 parent deltas. Pailune read neither, so 11 of 22 real-game
tests failed with `0.papgt checksum mismatch` or `truncated data`.

## Acceptance criteria

- [x] `meta/0.papgt` in the current layout parses; the legacy layout still parses.
- [x] Name and folder tries in the current layout resolve to the same names as before.
- [x] Pailune never writes the current layout: the PAPGT and PAMT rewrite paths refuse it.

## Resolution

Fixed. The layout is chosen per file or block from its bytes, not from the build number. See
`docs/paz-format.md` §4.1.1 and §5.2.

## Notes

Verified on the installed game (Steam app 3321460). The 64-byte PAPGT trailer and the leading
u32 are preserved as opaque values and not interpreted. Pailune does not write the current layout
because the trailer is not understood.

## Progress (2026-12-15)

Done: the PAPGT header and the name-trie varint layout are read; the record extension is taken from flags bits 8 to 11. Against the installed game, table bodies are found and the layouts are checked. The layout report now reports every table as "index changed in this game build", which disables format-3 edits for those tables. That is the intended safe result, and the layouts need regenerating for the installed build.

Fixed (paver and PATHC): `meta/0.paver` on build 2.7.1 is 28 bytes, with the checksum in its last four bytes (`pa_hash` of the bytes before it), so `parses_the_installed_archives` passes and the 10-byte layout still parses (`docs/paz-format.md` §3). `textures_match_the_pathc` passes: its reader was right, but the test picked textures by a `.dds` name that the current layout does not carry. It now uses group 0012's DDS extension ID (§5.2.1, §6.4); the assertions are unchanged.

Still failing against the installed game, with the same messages on the base commit `f69a518`: `deployed_overlay_against_vanilla` (a missing overlay file), `json_dry_run_against_the_installed_game`, `reads_the_item_table` ("index tiles"), `raw_field_change_on_the_real_item_table` ("unreadable table index"), `shipped_table_layouts_match_the_game` (format-3 disabled for 23 indexes), and `export_tables_for_layout_research` (LZ4 error on `…base.#10`). The last one is probably the same cause as the texture case, a record whose name lacks its extension; that is UNVERIFIED. Extension IDs are local to each group (§5.2.1), so a fix needs a per-group table.
