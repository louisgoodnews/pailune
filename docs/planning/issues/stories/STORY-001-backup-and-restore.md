---
id: STORY-001
type: story
title: "Backup and restore"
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

# STORY-001: Backup and restore

## Summary

One-file backups of settings (`config.toml`), the database (mods, load order, flags, variants, profiles, collections, journal) and optionally the staged mod folders; restore with validation; automatic backups with retention.

## Acceptance criteria

- [x] Backup and restore (M)

## Resolution

Delivered, recorded in docs/board.md: B-01 backups (`src/app_backup/`): one `.zip` with manifest, `config.toml` and an online SQLite snapshot (mod list, load order, flags, variants, profiles, collections, journal), full backups add the mod files; daily automatic backup (newest 10 kept); restore ne

## Notes

Legacy ID B-01 from docs/audit.md (addendum). Size M.
