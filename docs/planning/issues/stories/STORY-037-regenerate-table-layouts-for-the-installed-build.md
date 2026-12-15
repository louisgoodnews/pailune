---
id: STORY-037
type: story
title: "Regenerate table layouts for the installed build"
status: backlog
resolution: null
priority: high
epic: EPIC-003
milestone: MS-001
blocked_by: [BUG-034]
blocks: []
relates_to: [STORY-030]
duplicate_of: null
references: [docs/research/table-layouts.md, docs/paz-format.md]
commits: []
pull_requests: []
labels: [format, layouts, tables]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-037: Regenerate table layouts for the installed build

## Summary

The shipped layouts were derived from game 2.3.2. On the installed build, 13 of 23 layouts
decode every record after the reader change in `c5b6526`. The other 10 still differ from the
installed records, so their format-3 edits stay disabled.

## Acceptance criteria

- [x] Each of the 10 failing layouts is re-derived against the installed records, or is kept
      disabled with a recorded reason (CharacterGroupInfo, CraftToolGroupInfo, DropSetInfo,
      DyeColorGroupInfo, GimmickEventTableInfo, LevelGimmickSceneObjectInfo, LocalStringInfo,
      NPCActivityGroupInfo, SkillTreeGroupInfo, UITalkTreeInfo).
- [x] The `iteminfo` stack-count field offset is verified on the installed records before the
      format-3 raw-change test relies on it.
- [x] `shipped_table_layouts_match_the_game` passes, or lists only the layouts kept disabled.

## Notes

Research (`BUG-034` progress): record framing is fixed in the reader, so the payload starts at
`start + key_size + 4`. Failing-record counts on the installed build: DropSetInfo 15,417 of
15,421; GimmickEventTableInfo 1,163 of 1,175; NPCActivityGroupInfo 54 of 55; the rest fail on
every record. The `game_version` and `records` fields in `data/table-layouts.json` are stale.

Done on `claude/story-037-layouts` (2026-12-15). Seven layouts are re-derived and verified on every
installed record: LocalStringInfo, DyeColorGroupInfo, CraftToolGroupInfo, NPCActivityGroupInfo,
SkillTreeGroupInfo, CharacterGroupInfo, GimmickEventTableInfo. Three are kept disabled and removed
from `data/table-layouts.json`: DropSetInfo, LevelGimmickSceneObjectInfo, UITalkTreeInfo. The
reasons are in `docs/research/table-layouts.md` (section STORY-037). The DropSetInfo fixture test
is `#[ignore]`d while its layout is disabled.

Resolved on `claude/story-037-decided`: `iteminfo` `_maxStackCount` is a `u64` at payload byte 3
on the installed build (7 051 of 7 068 values in 1 to 1 000; bytes 1 and 2 are `ff ff` in 6 946
records). The partial layout has `_unnamed_bytes_1_2` (`fixed:2`, inferred) before it, and
`raw_field_change_on_the_real_item_table` passes on the installed game. The earlier "+1 confirmed"
claim is withdrawn (see `docs/research/table-layouts.md`).

DropSetInfo stays disabled. Measured on the installed build: index count width 2, key size 4,
15 421 records, names in the index, body record = `key | u32 ordinal | payload`. Payloads are
variable, 104 to 282 bytes; only 103 of 15 421 fit the 2.3.2 model (14 + 64n bytes), so that model
fits none. Its fixture test stays `#[ignore]`d.

The list gate was tightened: a `list:*` field is editable by name only if its name is certain or its
shape is unique in its table. This refuses `_craftToolInfoList`, `_materialInventoryInfoList` and
ten `charactergroupinfo` lists.

The story stays in backlog.
