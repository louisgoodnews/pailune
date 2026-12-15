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
- [ ] The `iteminfo` stack-count field offset is verified on the installed records before the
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

Open: `iteminfo` `_maxStackCount` is a `u64` at payload byte 3 on the installed build, not byte 1
(bytes 1 and 2 are `ff ff` in most records). The partial layout still passes `verify`, so the
raw-change test `raw_field_change_on_the_real_item_table` fails with "old bytes not found". The
passing layout was not changed here, so this criterion stays open and the story stays in backlog.
