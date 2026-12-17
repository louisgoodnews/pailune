---
id: GAP-001
type: gap
title: "Insert records into data tables"
status: open
resolution: null
priority: medium
area: game-data
epic: EPIC-003
story: null
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/audit.md, docs/board.md]
commits: []
pull_requests: []
labels: [legacy-import]
created: 2026-10-25
updated: 2026-12-17
---

# GAP-001: Insert records into data tables

## Summary

A-01 remainder: format 3 can change and insert nothing yet for table records. Table header index rewriting exists (format 3.1), but adding records is not supported.

## Acceptance criteria

- [ ] Resolved or explicitly accepted.

## Resolution

Not closed: the code and tests are written, but the build wave and the installed-game check are still open (see Notes).

Behaviour now in place, for a format-3 file's `new_record` intent:

- The intent copies a template record of the table (`template_key` or `source_key`, else the intent's `key`; or `template`, else its `entry`), gives it `new_key` and `new_name`, and appends it after the last record.
- `patches` (a list of `{field, new}`) are applied to the copy by the same rules as `set` intents. They need a verified layout; a plain copy does not.
- The record is written as the installed form requires: body `key | u32 ordinal | payload`, and an index row `key | name | offset | size`. The count grows by one, and the later rows keep their offsets. Only the installed form is supported.
- Inserts run before the file's other intents, so a `set` after a `new_record` reaches the new record.
- Refused, with a reason in the Log: no data table, no template, a missing `new_key` or `new_name`, a duplicate key or name, a key wider than 8 bytes or one that does not fit the key size, a legacy index, and a patch that `set` would refuse.

Documented in `docs/src/pailune_core/formats/table/insert/`, `docs/src/pailune_core/tables/format3/insert*`, `docs/paz-format.md` (section 10.2) and `docs/user-guide.md`.

## Notes

Found while importing the legacy plans (2026-12-15).

Open points:

- The record layout of an insert comes from the game's own index form (installed form, verified on the installed game for reads only). The insert itself has not been checked against the installed game, because no game-data write is verified yet (BUG-034, BUG-001).
- An appended record takes the next ordinal and the last position in the body. Where the game expects a particular header order of the index rows, the rows are written in body order; this is not confirmed in-game.
- After an insert, a later mod's raw `old`/`new` changes match the patched bytes only, because the reference copy used for overlapping mods no longer has the same length.
- `delete_record`, `clone_record` and `array_append` remain refused.
