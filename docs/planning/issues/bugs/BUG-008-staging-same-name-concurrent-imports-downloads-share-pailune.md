---
id: BUG-008
type: bug
title: "Staging: Same-name concurrent imports/downloads share .pailune-incoming-<name> and…"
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
references: [docs/audit.md#a-08]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-008: Staging: Same-name concurrent imports/downloads share .pailune-incoming-<name> and…

## Summary

Same-name concurrent imports/downloads share `.pailune-incoming-<name>` and `downloads/<file>.part`; a non-replacing import can still delete an existing `dest`.

## Acceptance criteria

- [x] Unique work and `.part` names per job; no-replace final rename.

## Resolution

Delivered, recorded in docs/board.md: A-08 Unique work/archive names; atomic name claim.

## Notes

Legacy ID A-08 from docs/audit.md. Epic: EPIC-002.
