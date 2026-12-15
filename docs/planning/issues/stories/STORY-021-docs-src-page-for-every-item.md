---
id: STORY-021
type: story
title: "Write a docs/src page for every top-level item"
status: backlog
resolution: null
priority: medium
epic: EPIC-018
milestone: null
blocked_by: [STORY-019]
blocks: []
relates_to: [STORY-020]
duplicate_of: null
references: [docs/rules/documentation.md, docs/templates/item-doc.md, scripts/source/check_source.py]
commits: []
pull_requests: []
labels: [restructuring, documentation]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-021: Write a docs/src page for every top-level item

## Summary

1267 top-level items have no page under `docs/src/`. The rules require one page per item, at
`docs/src/<crate>/<path>/<kind>_<name>.md`, following `docs/templates/item-doc.md`. The check
`scripts/source/check_source.py` enforces the path; the content is reviewed.

## Acceptance criteria

- [ ] Every top-level item outside `tests/` has a page at the path the checker expects.
- [ ] Each page follows `docs/templates/item-doc.md` (kind, source, visibility, purpose, errors, notes).
- [ ] The 1267 "missing docs/src" entries are removed from `scripts/source/baseline.txt`.
- [ ] `scripts/check.sh` passes.

## Resolution

Not started.

## Notes

- The page skeleton can be generated from the item's signature. The purpose text is written by hand
  and must be checked against the code, not copied from the doc comment.
- Runs after STORY-019, because file paths change when files are split.
