---
id: STORY-027
type: story
title: "Health check (Doctor)"
status: backlog
resolution: null
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-027: Health check (Doctor)

## Summary

Orphan links, stale .bak files and a mismatched 0.papgt are found only by chance. Add a read-only check that reports them, and repairs only with confirmation.

## Acceptance criteria

- [ ] The check finds orphan links, stale .bak files and a mismatched 0.papgt.
- [ ] It is read-only by default.
- [ ] Repairs run only after confirmation, through the existing unlink and journal rules.

## Resolution

Not started.

## Notes

Main risk: False positives. Start read-only and report only.

Depends on: The symlink journal and the PAMT checker.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
