---
id: BUG-026
type: bug
title: "Config: Jobs keep the config snapshot from submit time: a queued Apply can deploy into the…"
status: fixed
resolution: fixed
severity: minor
priority: medium
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/audit.md#a-26]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-026: Config: Jobs keep the config snapshot from submit time: a queued Apply can deploy into the…

## Summary

Jobs keep the config snapshot from submit time: a queued Apply can deploy into the old game folder after a change. JSON folder accepts `..`.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-26 Game folder cannot change while game-folder jobs are queued; JSON link folder removed.

## Notes

Legacy ID A-26 from docs/audit.md. Epic: EPIC-002.
