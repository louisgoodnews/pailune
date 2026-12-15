---
id: STORY-025
type: story
title: "Dry run before Creator Apply"
status: backlog
resolution: null
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: [STORY-031]
relates_to: [STORY-024]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-025: Dry run before Creator Apply

## Summary

Creator Apply deploys without a check against the installed game, unlike JSON mods. Run the existing dry run first and show the result.

## Acceptance criteria

- [ ] Apply shows every change and its check result before it deploys.
- [ ] A change the game would refuse blocks Apply with a reason.
- [ ] The dry run only reads files.

## Resolution

Not started.

## Notes

Main risk: Low, because the dry run only reads.

Depends on: STORY-024 is optional.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
