---
id: STORY-007
type: story
title: "Save-game analysis and editing"
status: done
resolution: completed
priority: high
epic: EPIC-011
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/audit.md, docs/board.md]
commits: []
pull_requests: []
labels: [legacy-import, owner-request]
created: 2026-10-25
updated: 2026-12-15
---

# STORY-007: Save-game analysis and editing

## Summary

Reverse-engineer the save format and document what it holds (read-only); editing only after the format is understood and round-trips byte for byte.

## Acceptance criteria

- [x] Save-game analysis and editing (L (research first))

## Resolution

Read-only save decoding, inspector, byte-identical re-encode, editing with backups. See docs/save-format.md.

## Notes

Legacy ID B-07 from docs/audit.md (addendum). Size L (research first).
