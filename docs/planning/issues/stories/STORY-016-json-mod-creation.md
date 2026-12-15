---
id: STORY-016
type: story
title: "JSON mod creation"
status: done
resolution: completed
priority: high
epic: EPIC-015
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

# STORY-016: JSON mod creation

## Summary

Start a new JSON mod, browse the game's data tables, pick records and fields (or raw bytes) and turn them into checked changes, test them in game, package the result for sharing.

## Acceptance criteria

- [x] JSON mod creation (L)

## Resolution

Delivered, recorded in docs/board.md: B-16 JSON mod creation (steps 5–6: test loop & Nexus packaging): in-editor test loop (`⚡ Apply`, `▶ Test (Apply & Launch)`), automatic table-version offset shift detection with one-click rebase (`document::rebase_offset`), and one-click packaging modal generat | B-16 JSON mod creation (step 4: check against the game / dry run): live verification of format-2 byte patches and format-3 field intents against installed game data; checks table record/field presence, original byte matches, table length preservation, and over

## Notes

Legacy ID B-16 from docs/audit.md (addendum). Size L.
