---
id: BUG-005
type: bug
title: "Deleting a disabled-but-deployed mod leaves dangling links"
status: fixed
resolution: fixed
severity: critical
priority: critical
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/audit.md#a-05]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-005: Deleting a disabled-but-deployed mod leaves dangling links

## Summary

Redeploy is decided by `entry.enabled`, not by whether the manifest links into the mod. Links then point at deleted files and the originals stay in `.bak`.

## Acceptance criteria

- [x] decide by `manifest.links.any(source starts_with staging/<name>)`.

## Resolution

Delivered, recorded in docs/board.md: A-05 Delete redeploys whenever the manifest links into the mod.

## Notes

Legacy ID A-05 from docs/audit.md. Epic: EPIC-002.
