---
id: BUG-025
type: bug
title: "Instance: The nxm queue can lose links (append vs rename race)"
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
references: [docs/audit.md#a-25]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-025: Instance: The nxm queue can lose links (append vs rename race)

## Summary

The `nxm` queue can lose links (append vs rename race); a second start without arguments exits silently.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-25 nxm queue loss (replaced by the spool).

## Notes

Legacy ID A-25 from docs/audit.md. Epic: EPIC-002.
