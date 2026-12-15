---
id: STORY-020
type: story
title: "Document every top-level item and file header"
status: in-progress
resolution: null
priority: high
epic: EPIC-018
milestone: null
blocked_by: [STORY-019]
blocks: []
relates_to: [STORY-021]
duplicate_of: null
references: [docs/rules/documentation.md, docs/rules/agents.md, scripts/source/check_source.py]
commits: []
pull_requests: []
labels: [restructuring, documentation]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-020: Document every top-level item and file header

## Summary

121 top-level items have no `///` comment, and 13 `.rs` files have no `//!` header. The rules
require both (documentation rules, Inline). The comments say what each item is for, not what the code
does line by line.

## Acceptance criteria

- [ ] Every `fn`, `struct`, `enum`, `trait`, `type`, `const` and `static` outside `tests/` has a `///` comment.
- [ ] Every `.rs` file starts with a `//!` comment that says what the file is for.
- [ ] The 121 "has no /// doc comment" entries are removed from `scripts/source/baseline.txt`.
- [ ] `scripts/check.sh` passes.

## Resolution

In progress. The three items the split exposed are documented: `SUPPORT` and `TASKS` in
`src/ui/guide/topics/`, and `change_row` in `src/ui/views/json_editor/changes/byte_row.rs`, where a
plain `//` line had sat between the `///` block and the item. These are merged on
`integrate/story-019`.

Open: the 121 "has no /// doc comment" entries that predate the split are still in
`scripts/source/baseline.txt`, and so are the 13 files without a `//!` header. The story is done when
those are written and their baseline entries removed.

## Notes

- Runs after STORY-019, so each header describes the file it now is.
- Do not restate the code. Say why the item exists (documentation rules, Inline).
