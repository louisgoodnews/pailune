---
id: BUG-007
type: bug
title: "Staging: sync during an update's remove_dir_all + rename window drops the mod's order, flags…"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/audit.md#a-07]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-007: Staging: sync during an update's remove_dir_all + rename window drops the mod's order, flags…

## Summary

`sync` during an update's `remove_dir_all` + rename window drops the mod's order, flags and Nexus ref (`install.rs` swap, `registry.rs` sync).

## Acceptance criteria

- [x] Swap with renames only (old → trash, new → dest, then delete the trash); tolerate per-mod scan errors.

## Resolution

Delivered, recorded in docs/board.md: A-07 Rename-only swap; tolerant scan; updates of deleted mods fail.

## Notes

Legacy ID A-07 from docs/audit.md. Epic: EPIC-002.
