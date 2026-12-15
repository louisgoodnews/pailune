---
id: BUG-009
type: bug
title: "Deploy: Case: a mod shipping Bin64/x.asi is classified as bin64 but linked with its original…"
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
references: [docs/audit.md#a-09]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-009: Deploy: Case: a mod shipping Bin64/x.asi is classified as bin64 but linked with its original…

## Summary

Case: a mod shipping `Bin64/x.asi` is classified as `bin64` but linked with its original case, which creates a second `Bin64/` directory on Linux.

## Acceptance criteria

- [x] Resolve each path component case-insensitively against existing directories.

## Resolution

Delivered, recorded in docs/board.md: A-09 Case-insensitive game paths.

## Notes

Legacy ID A-09 from docs/audit.md. Epic: EPIC-002.
