---
id: GAP-004
type: gap
title: "Docs and table layouts disagree on the table count"
status: open
resolution: null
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

- [ ] The layout count and the docs agree, with the editable-field definition stated.
- [ ] The cause of the drift is recorded.

## Resolution

Not closed.

## Notes

Found by the owner-decisions research. Needed before DEC-022 can be applied, because the ranking depends on the layout file.
