---
id: BUG-032
type: bug
title: "Spec style: some public items lack rustdoc"
status: fixed
resolution: fixed
severity: trivial
priority: low
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-007]
duplicate_of: null
references: [docs/audit.md#a-32]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-032: Spec style: some public items lack rustdoc

## Summary

Spec style: some public items lack rustdoc; two spots nest 8–9 levels; `match` on `bool` in several places.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-32 rustdoc on every function and constant outside the UI views (views follow in B-04); deepest non-UI nesting (parallel update check) flattened.

## Notes

Legacy ID A-32 from docs/audit.md. Epic: EPIC-007.
