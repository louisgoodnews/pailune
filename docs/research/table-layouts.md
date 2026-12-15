# Research: deriving the game's table layouts (A-01, format 3)

Owner decision (2026-10-26): derive Pailune's own layouts from the game instead of shipping
community schemas, so field definitions match the game exactly. This page records what the
game reveals and the method. Everything below was measured read-only on build 2.3.2.

## What the data says

* 134 tables in `0008/gamedata/binarystaticinfo__/bin/`: `*.staticinfobody` plus a
  `*.staticinfoheader` index; 128 parse with Pailune's index reader, 296 155 records in total.
* No schema ships with the data. Records are `key | u32 name_len | name | payload`; the
  payload has no type information.
* 24 tables have fixed-size payloads (e.g. `categoryinfo` 7 bytes, `gimmickgateinfo` 21,
  `actionpointinfo` 230, `characterappearanceindexinfo` 17); the rest vary, up to 1.5 MB per
  record (`questinfo`).

## What the executable says

* The data sections of `CrimsonDesert.exe` contain `Class` / ` _field` string pairs (likely
  serializer messages): 513 classes with their field names, e.g. 115 for `ItemInfo`.
* Nothing in the data sections points at these strings; the engine registers its reflection
  at runtime in code. That code is in protected sections (`.xtext`, `.xtls`), and Pailune does
  not analyse it — only plain data is read, nothing is executed, decrypted or modified.
* Sizes agree with names for small tables: `CategoryInfo` = `_isBlocked` (1) + three category
  indexes (2 each) = 7 bytes; `GimmickGateInfo` = `_isBlocked` (1) + `_position` (12) +
  `_rotation` (4) + `_fieldInfo` (4) = 21. `_key` and `_stringKey` are the record header.
* The string order matches the serialization order in runs: an `ItemInfo` record starts with
  `_isBlocked` (byte 0), `_maxStackCount` (u64 = 100), `_itemName` (localisation reference
  `"9448928051312"`), and `_brokenItemPrefixString` (`…313`) follows shortly after — the same
  order as the strings. Other parts of the record do not follow the string order directly.

## Method

1. **Names**: read the `Class _field` pairs from the player's own executable at runtime (no
   game data is redistributed), cached per game build.
2. **Layout inference per table**: candidate types per field from its name and context
   (`_is*` → bool, `*Key`/`*Info` → key of the referenced table, `*List` → `u32 count` +
   elements, localisation strings, `_position` → 3 floats, nested `*Data` classes recursively);
   the order from the string runs, refined by search.
3. **Verification, not guessing**: a layout is accepted only if it decodes **every record of
   the table with no byte left over**, and every reference field points at an existing key of
   its table. Fields whose order cannot be proven (same-sized neighbours) are marked and not
   offered for editing.
4. **Per build**: layouts are tagged with the game version (`0.paver`) and re-derived after
   updates; a table whose layout no longer verifies disables its format-3 patches with a clear
   message instead of writing wrong bytes.
5. **Format 3**: `set` (and raw `old/new`) on fields with verified layouts; engine names
   (`_maxStackCount`) and their snake_case forms (`max_stack_count`) are accepted.

## Results (phase 1, 2026-10-26)

* The field names come from the deserializer's own messages ("<Class>의 <field>를 읽어들이는데
  실패했다" — "failed to read <field> of <Class>"): 657 classes.
* Records start with `_isBlocked`; in many classes the remaining fields follow the message order
  rotated to start there, but not in all (`EquipTypeInfo`, `VehicleInfo` differ), so the order is
  evidence, not proof.
* Exact fit alone is ambiguous for fixed runs (`CategoryInfo` fits 1+1+4 and 2+2+2). Layouts are
  therefore chosen by **minimum description length** — wrong boundaries in little-endian data
  produce large numbers — among all layouts that fit every sampled record exactly; a field's
  offset is *proven* when every exact layout agrees.
* **Names**: fields of equal size can swap without breaking an exact fit, so a name is certain
  only if its shape is unique in the class (and `_isBlocked` at offset 0, seen in every table).
* Shipped: **23 tables, 134 fields** at phase 1 (`data/table-layouts.json`, game 2.3.2; now **20 tables, 90 fields**, see STORY-037 below), each
  verified on every record of the installed game, also in Pailune's Rust decoder
  (`shipped_table_layouts_match_the_game`). The tool is in `tools/table-layouts/`.
* **Editable fields** are defined in code by `Field::editable()` (`src/tables/schema.rs`), the gate
  that format-3 mods pass before a field may be changed by name. A field is editable when it is
  (a) `fixed:N` with a proven offset and a certain name, or (b) a `list:*` field with a proven or
  inferred offset, or (c) a `struct` field. Counted from the shipped file at phase 1: **48 editable** (**44** after STORY-037)
  (29 by rule (a), 19 by rules (b) and (c); the two sets do not overlap).
* The layout file's own `name_certain` flag is a different count: **42** fields. The export tool
  prints that count as "editable fields" (`tools/table-layouts/export.py`), but it is not the mod
  gate. Use 48 when speaking of what mods may edit.
* Drift cause: the counts above were written at phase 1 (commit `8be01b6`, 21 tables, 129 fields).
  `iteminfo` was added later (`d21281f`, +1 table, +2 fields) and `dropsetinfo` in `7c018a8`
  (+1 table, +3 fields), and neither commit updated the counts. At phase 1 the "38" was the export
  tool's `name_certain` count (38 at that commit); the mod gate was narrower then (fixed fields only,
  26) and gained the list and struct rules in `1b76823`.
* Not solved yet: tables whose classes nest structures, optional blocks and other string forms —
  including `iteminfo` (the inference reaches field 47 of 113), `dropsetinfo`, `skill`,
  `storeinfo`, `buffinfo`, `characterinfo`.

## Phase 2 notes: `ItemInfo` (in progress)

Decoded consistently on items of very different kinds (arrow, book, recipe):

| Field | Encoding |
|-------|----------|
| `_isBlocked` | u8 |
| `_maxStackCount` | u64 |
| `_itemName` | localised string: `u32 table (0x7007), u8, u32 owner key (= record key), u32 len, text` |
| `_brokenItemPrefixString` | localised string; empty = 13 zero bytes |
| `_useMapIconAlert` | u8 |
| `_itemType` | u16 |
| `_materialKey`, `_materialMatchInfo` | u32 |
| `_consumableTypeList`, `_itemUseInfoList` | `u32 count` + u32 keys |

After these the message order no longer predicts the bytes: a run of 4-byte hashes follows
(`0xEAC5E173` recurs and is probably the hash of an empty string), then the description
(`loc 0x7107…`, `_itemDesc`, which sits much later in the message list). Nested classes are named
in the executable as well (`ItemIconData`, `DropDefaultData`, `EnchantData`, `DockingChildData`,
`ItemInfo_SharpnessData`, …), so nested layouts can be derived the same way once the order rules
are understood.

### Outside evidence: *Fat Stacks* (format 3, 2026-08-27, checked 2026-10-26)

A published format-3 mod (`target: iteminfo.pabgb`, 2391 intents `set max_stack_count`, each with
`entry` and `key`, files for 2x … 100x and 999999). For every intent the record named by `key`
has the named `entry`, and `new` is a multiple of the u64 at payload offset +1 in all seven
multiplier files. The earlier reading of this as "`_maxStackCount` = u64 at +1, confirmed on 2391
records" is **not relied on any more**: on the installed build the u64 is at payload byte 3 (see
the STORY-037 section below), and bytes 1 and 2 are `ff ff` in most records. The 2026-10-26
in-game arrow test (stack 100 to 999) was recorded against the +1 offset and is not re-verified
here. Since 2026-10-26 Pailune ships a **partial layout** for `iteminfo`, checked on every record,
with the rest of each record left untouched. Its current fields are `_isBlocked`,
`_unnamed_bytes_1_2` (inferred, not editable) and `_maxStackCount` (u64 at byte 3, proven).

### Phase 2 results so far

* With a recursive engine (`tools/table-layouts/engine.py`: nested classes from the executable's
  names, element layouts solved where the parent search reaches the field), the `ItemInfo` prefix
  is established on 6 753 of 6 816 records: `_isBlocked u8, _maxStackCount u64, _itemName loc,
  _brokenItemPrefixString loc, _useMapIconAlert u8, _itemType u8, _materialKey u8,
  _materialMatchInfo u32, _consumableTypeList list<u32>, _itemUseInfoList list<u32>,
  _itemIconList list<ItemIconData{hash, hash, u8, list<u32>, u8}>, _mapIconPath hash`.
* Then exactly 10 bytes (u8 0/1, u8 enum, hash, the same hash again) precede `_itemDesc`. No
  field with a message fits there, so **the message lists are incomplete**: some fields are read
  by helpers that report no per-field error.
* The empty-string hash `0xEAC5E173` equals lookup3 with seed `0x0C182284`, but neither that nor
  the archive seed reproduces other hashes, so names cannot be confirmed through hashed values.
* Consequence: shapes of the large tables can be proven from data, **names cannot** — not without
  analysing the deserializer's code, which is in protected sections and stays off-limits.

### What works regardless

Raw `old`/`new` intents need only record boundaries, which every table index gives, so they work
on **all 128 tables** (checked on the real `iteminfo`: `Pyeonjeon_Arrow` stack 100 → 999). `set` by
field name stays limited to verified layouts.

### Ways forward for names in large tables

1. **In-game confirmation** of the most-modded fields (stack sizes, prices, drop rates,
   cooldowns): change one candidate field in a test mod, observe the effect, record the name with
   its evidence. Exact, but one field at a time and needs the owner's play testing.
2. **Semantic evidence** from values (e.g. arrows stack to 100), marked as inferred and never
   editable by name without (1).

### `DropSetInfo` (confirmed in-game in Batch 1)

Header: `u8 _isBlocked, u8, u32, u32, hash, u32 count` (14-byte header), then `count` drop entries of 64 bytes
in `_dropInfoList`: `+0 u8 _entryType, +1 u32 _itemKey, +5 (21 bytes padding), +26 u32 _dropRate (1 000 000 = 100 %),
+30 (12 bytes padding), +42 u64 _minDropCount, +50 u64 _maxDropCount, +58 u16 (ffff), +60 u32 _itemKeyRef`.
Confirmed in game across animal hunting yields (`DropSet_Middle_Animal_Common`, `DropSet_Small_Animal_Common`),
fishing drops, and container rewards (`DropSet_BoxBarrel_01`, `DropSet_Pot_01`). Shipped in `data/table-layouts.json`
with nested `list:struct` format-3 resolution (`_dropInfoList[*]._dropRate`, `_dropInfoList[0]._minDropCount`,
`_dropInfoList[0]._maxDropCount`).

## STORY-037: layouts for the installed build

The reader now reads the installed index form (`c5b6526`). Ten shipped layouts failed on the
installed records. Each was re-derived against every installed record (a layout is kept only if
it decodes every record exactly, with no byte left over) or removed and recorded here.

**Re-derived and verified on every installed record** (7 tables):

* `localstringinfo` (51 779 records): `_isBlocked u8, _isVisible u8, _gameString loc`. The
  localised string now starts at byte 2, not byte 1.
* `dyecolorgroupinfo` (10): `_isBlocked, _iconPath u32, _dyeColorDataList` (22-byte elements,
  raw), `_dyeColorGroupName loc`. The element fields are not resolved.
* `crafttoolgroupinfo` (12): `_isBlocked`, then two `u8` (`_craftToolType` int,
  `_ignoreReduceMaterialCountBuff` bool), then two `u16` lists. The two `u8` offsets are
  inferred: both orders fit, so they are not editable by name.
* `npcactivitygroupinfo` (55): `_isBlocked`, `_useContentsOnly u8`, then two 4-byte scalars, then
  the `u32` list. Four orders of the scalars fit; the order used is the one whose float values
  are plausible (0 to 14) and whose int values are keys (about 1 000 000). The scalars are
  inferred.
* `skilltreegroupinfo` (18): `_isBlocked`, a 12-byte block, `_skillTreeInfoList` (`u32`
  elements), two `loc` fields. The executable names three fields for the block
  (`_uiTextureIconPath`, `_characterInfo`, `_factionNodeInfo`), but their split is not proven,
  so the block is one raw field named `_headerBlock`, inferred and not editable.
* `charactergroupinfo` (518): `_isBlocked`, `_groupName` (4 bytes, raw), `_stopAnimConstraintDead`
  (1 byte), then ten lists. `_groupGenderList` is now a list of 4-byte elements, not strings. The
  two scalars are inferred.
* `gimmickeventtableinfo` (1 175): `_isBlocked`, then 7 bytes of scalars (a 4-byte, and two
  1-byte fields in an order not proven, inferred), then `_descriptionText str` as the last field.

**Kept disabled** (removed from `data/table-layouts.json`, so format-3 edits to them refuse with
"no verified layout for this table yet"):

* `dropsetinfo`: the installed table has 15 421 records (128 in game 2.3.2). Measured on the
  installed index: count width 2, key size 4, names stored in the index, and each body record is
  `key | u32 ordinal | payload`. Payloads are variable, 104 to 282 bytes. Only 103 of 15 421
  payloads fit the 2.3.2 model (14 + 64n bytes), so the model fits none of the records. No
  consistent list count and entry size was found. Its test
  (`src/tables/tests/dropset.rs`) checks the refusal: no layout exists, and a format-3 edit is
  refused with "no verified layout". It runs on in-memory fixtures, so it is not ignored.
* `levelgimmicksceneobjectinfo` (251 records): the 2.3.2 `_levelName` string is not at byte 1
  (249 of 251 records fail there). The 28-field layout nests classes (`fixed:32` and list-of-struct
  entries) whose installed shapes are not resolved.
* `uitalktreeinfo` (175 records): payloads are 68, 76 or 78 bytes with no shared field order. In the
  68-byte records the 2.3.2 children list at byte 5 reads a count of about 2.6 billion.

**Fixed: `iteminfo` stack count.** On the installed build `_maxStackCount` is a `u64` at payload
byte 3, not byte 1. Bytes 1 and 2 are `ff ff` in 6 946 of 7 068 records (other values in the rest,
with stack 1 for `AbyssGear` items). The 7 051 records whose `u64` at byte 3 lies in 1 to 1 000
include `Pyeonjeon_Arrow` (100). The partial layout now lists the two bytes before it as
`_unnamed_bytes_1_2` (`fixed:2`, inferred, not editable), so `_maxStackCount` sits at byte 3. The
raw-change test `raw_field_change_on_the_real_item_table` passes on the installed build.

**Editable gate.** A `list:*` field is editable by name only if its name is certain, or if its
shape is unique among the table's top-level fields (`Table::has_unique_shape`). Name-uncertain
lists that share a shape are refused: `crafttoolgroupinfo` `_craftToolInfoList` and
`_materialInventoryInfoList` (both `list:2`), and ten lists in `charactergroupinfo` (five `list:4`,
two `list:2`, three `list:1`).

Result: `shipped_table_layouts_match_the_game` checks 20 layouts and all pass. The shipped file
has 90 fields and 32 editable fields (44 before the list gate).

## Order of work

Fixed-size tables first (done: phase 1), then the tables mods target most — `iteminfo` (done: partial),
`dropsetinfo` (done: partial), `skill`, `storeinfo`, `characterinfo`, `buffinfo` — one at a time, each with its
own verification report.
