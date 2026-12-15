---
id: STORY-029
type: story
title: "Mod requirements and conflict metadata"
status: backlog
resolution: null
priority: medium
epic: EPIC-020
milestone: MS-006
blocked_by: []
blocks: [STORY-032, STORY-034]
relates_to: [EPIC-015]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-029: Mod requirements and conflict metadata

## Summary

Users miss that a mod needs another, such as an ASI loader or a base mod. Add requirements to modinfo.json and warn on missing ones.

## Acceptance criteria

- [ ] modinfo.json accepts requirements, additively.
- [ ] A missing requirement warns and never blocks.
- [ ] Existing mods still load unchanged.

## Resolution

Not started.

## Notes

Main risk: Schema change. Keep it additive and warn only.

Depends on: none

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
