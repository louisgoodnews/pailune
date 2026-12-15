---
id: BUG-002
type: bug
title: "Deploy is not crash-safe; the manifest is written only at the end"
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
references: [docs/audit.md#a-02]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-002: Deploy is not crash-safe; the manifest is written only at the end

## Summary

The manifest is saved empty after undeploy, links and `.bak` renames happen in memory, and the manifest is persisted only after the loop. Closing the window kills worker threads mid-job; a panic has the same effect. The result is orphan symlinks and stranded `.bak` files that Unlink and Clean Slate cannot revert. A later Apply may even back up an orphan symlink as the 'original'.

## Acceptance criteria

- [x] write-ahead journaling (persist each record before touching the filesystem), treat symlinks into staging as Pailune's own, and block window close while exclusive jobs run.

## Resolution

Delivered, recorded in docs/board.md: A-02 Write-ahead link journal; stale links adopted; close refused once during game-folder jobs. Tested by interrupting a deploy before/after every journal write.

## Notes

Legacy ID A-02 from docs/audit.md. Epic: EPIC-002.
