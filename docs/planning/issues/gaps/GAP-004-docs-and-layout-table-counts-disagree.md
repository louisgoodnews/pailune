---
id: GAP-004
type: gap
title: "Docs and table layouts disagree on the table count"
status: resolved
resolution: delivered
priority: medium
area: docs
epic: EPIC-022
story: null
milestone: MS-006
blocked_by: []
blocks: [STORY-035]
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-022-next-table-families.md, docs/research/owner-decisions-2026-12-15.md, docs/research/table-layouts.md, data/table-layouts.json]
commits: []
pull_requests: []
labels: [legacy-import, docs]
created: 2026-12-15
updated: 2026-12-15
---

# GAP-004: Docs and table layouts disagree on the table count

## Summary

`data/table-layouts.json` has 23 tables and 134 fields. The docs (`docs/research/table-layouts.md` and
`docs/board.md`) say 21 tables and 129 fields, and 38 editable fields. The cause is not known.

## Acceptance criteria

- [x] The layout count and the docs agree, with the editable-field definition stated.
- [x] The cause of the drift is recorded.

## Resolution

Docs corrected to the shipped file: 23 tables, 134 fields. Editable fields are the ones
`Field::editable()` (`src/tables/schema.rs`) accepts: 48 in the shipped file. The layout file's
`name_certain` flag marks 42 fields; the export tool prints that as "editable", and it is not the mod gate.
Drift cause: the 21 / 129 / 38 counts were written at phase 1 (`8be01b6`). `iteminfo` (`d21281f`, +1 table,
+2 fields) and `dropsetinfo` (`7c018a8`, +1 table, +3 fields) came later and did not update the counts. The
"38" was the `name_certain` count at phase 1. No data change: `data/table-layouts.json` is correct.
Updated: `docs/research/table-layouts.md`, `docs/board.md` (phase 1 note), `docs/research/jmm-comparison.md`,
`CHANGELOG.md` (Unreleased line).

## Notes

Found by the owner-decisions research. Needed before DEC-022 can be applied, because the ranking depends on the layout file.
