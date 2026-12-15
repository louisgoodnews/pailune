---
id: BUG-016
type: bug
title: "Nexus: Update check compares mod-page versions instead of the file file_updates chain"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/audit.md#a-16]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-016: Nexus: Update check compares mod-page versions instead of the file file_updates chain

## Summary

Update check compares mod-page versions instead of the file `file_updates` chain; one 404/429 aborts the whole check; free-account `nxm` updates never replace.

## Acceptance criteria

- [x] Follow the file chain, collect per-mod results, honour `replace_target` for nxm.

## Resolution

Delivered, recorded in docs/board.md: A-16 Update check follows the `file_updates` chain; per-mod failures; nxm updates replace.

## Notes

Legacy ID A-16 from docs/audit.md. Epic: EPIC-004.
