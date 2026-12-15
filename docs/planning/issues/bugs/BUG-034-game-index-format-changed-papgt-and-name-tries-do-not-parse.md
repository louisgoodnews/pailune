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
blocks: [STORY-037]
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

Done: the PAPGT header and the name-trie varint layout are read; the record extension comes from
flags bits 8 to 11, mapped per pack group. The installed index form (names in the header, body
records `key | u32 ordinal | payload`) is read by `patch::table::parse_index` when it validates
against the body (commit `c5b6526`). A size change whose index cannot be rewritten is refused
before the body changes.

Against the installed game (ignored tests, group 0008 and the others):
- Passing: `reads_the_item_table` (7,068 records), `json_dry_run_against_the_installed_game`,
  `parses_the_installed_archives`, `export_tables_for_layout_research`, `textures_match_the_pathc`,
  the deployed overlay (skips when group 0100 is absent), and 13 of the 23 shipped layouts.
- Still failing:
  - `shipped_table_layouts_match_the_game`: 10 layouts still differ from the installed records
    (tracked in STORY-037). Their format-3 edits stay disabled.
  - `raw_field_change_on_the_real_item_table`: the test assumes the `iteminfo` stack count is at
    payload+1. The installed build has the value 100 there in no record (it is at payload+3 in
    420). The test premise is wrong; the offset needs verifying before the test changes.

Extension IDs (`docs/paz-format.md` §5.2.1, 2026-12-15): the ID is local to a pack group, so no
global ID table is valid. The former global `8/9 = staticinfo` rule named every DDS texture of
group 0000 `.staticinfoheader`. `extension::VERIFIED` now maps (group, ID) to a suffix for 22
verified pairs (the two staticinfo files of group 0008, DDS pairs, and pairs that decrypt to exact
LZ4 size). Other pairs keep the placeholder `.#N`. Encrypted entries with an unknown suffix still
fail to extract (`export_tables_for_layout_research`).

Game-test causes, installed build:
- `reads_the_item_table` and `json_dry_run_against_the_installed_game` (`Option::unwrap` on
  `None` at `src/overlay/tests/machine.rs:90`): `patch::table::parse_index` returns `None` for
  every staticinfoheader in group 0008 (0 of 136 tile). The header is a name-bearing index
  (`u16 count | key[ks] | name | body_offset | size`), not the u16 + pair layout the reader
  assumes. Count 7 068 for `iteminfo`, expectation 6 816. The body holds no names, so the
  name-anchored JSON path cannot resolve on this build. Not fixed: the reader change needs new
  layouts and a decision on `entry` + `rel_offset` anchors, and a wrong guess would patch the
  wrong bytes.
- `raw_field_change_on_the_real_item_table`: fails on the same reader (`unreadable table index`).
- `deployed_overlay_against_vanilla`: group `0100` is absent on this machine. The test now
  skips with a message.
- `export_tables_for_layout_research`: not `NotFound`. One encrypted entry,
  `fieldreviveinfo_misc.base` (ID 10 in group 0008), has no suffix that decrypts it, so
  extraction fails.
