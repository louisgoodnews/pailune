---
id: STORY-030
type: story
title: "Game-update layout report"
status: backlog
resolution: null
priority: medium
epic: EPIC-020
milestone: MS-006
blocked_by: []
blocks: [STORY-035]
relates_to: [EPIC-003]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-030: Game-update layout report

## Summary

After a game patch, users do not know which table mods still apply. Report which layouts still match the installed build.

## Acceptance criteria

- [ ] The report lists each table layout and whether it still matches.
- [ ] The report is read-only; it never deploys.
- [ ] A wrong verdict is covered by a test.

## Resolution

Not started.

## Notes

Main risk: A wrong verdict. Report only, never deploy.

Depends on: The table verification and update detection.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
