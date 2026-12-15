---
id: STORY-012
type: story
title: "Mod list backup, export and import"
status: done
resolution: completed
priority: medium
epic: EPIC-008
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

# STORY-012: Mod list backup, export and import

## Summary

A portable mod list (order, enabled flags, chosen options, Nexus origins, collection membership) that can be exported, shared and imported to reinstall the same setup elsewhere.

## Acceptance criteria

- [x] Mod list backup, export and import (S–M)

## Resolution

Delivered, recorded in docs/board.md: B-12 portable mod lists (`src/modlist/`): versioned JSON (order, flags, options, source, Nexus origin, collections); import matches by Nexus id then name, reorders and flags, lists missing mods (download all for Premium, Nexus pages otherwise) and re-applies t

## Notes

Legacy ID B-12 from docs/audit.md (addendum). Size S–M.
