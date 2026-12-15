---
id: BUG-006
type: bug
title: "The 'pending changes' flag is unreliable"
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
references: [docs/audit.md#a-06]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-006: The 'pending changes' flag is unreliable

## Summary

`dirty` is session-only, is cleared even when the selection changed during Apply, and is not set by Unlink all, so Play can launch vanilla or with stale mods.

## Acceptance criteria

- [x] keep a registry revision in the DB and record the deployed revision; pending = `deployed_rev != registry_rev`.

## Resolution

Delivered, recorded in docs/board.md: A-06 Pending changes = stored registry revision vs deployed revision.

## Notes

Legacy ID A-06 from docs/audit.md. Epic: EPIC-002.
