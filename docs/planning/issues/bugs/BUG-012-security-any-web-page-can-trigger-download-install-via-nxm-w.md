---
id: BUG-012
type: bug
title: "Security: Any web page can trigger download + install via nxm:// with no confirmation"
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
references: [docs/audit.md#a-12]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-012: Security: Any web page can trigger download + install via nxm:// with no confirmation

## Summary

Any web page can trigger download + install via `nxm://` with no confirmation; Premium needs no key.

## Acceptance criteria

- [x] Confirmation dialog listing mod and file; require `key`/`expires`.

## Resolution

Delivered, recorded in docs/board.md: A-12 nxm links require key/expiry; every download confirmed in a dialog.

## Notes

Legacy ID A-12 from docs/audit.md. Epic: EPIC-004.
