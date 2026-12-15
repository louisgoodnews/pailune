---
id: BUG-004
type: bug
title: "Downloads longer than 30 s always fail"
status: fixed
resolution: fixed
severity: critical
priority: critical
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/audit.md#a-04]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-004: Downloads longer than 30 s always fail

## Summary

`timeout_global(30s)` in ureq 3 covers the response body. Reproduced: a 3 s global timeout fails at 3.006 s while the body is still streaming.

## Acceptance criteria

- [x] a separate download agent without a global timeout, keeping connect and response timeouts.

## Resolution

Delivered, recorded in docs/board.md: A-04 Download client without an overall timeout.

## Notes

Legacy ID A-04 from docs/audit.md. Epic: EPIC-004.
