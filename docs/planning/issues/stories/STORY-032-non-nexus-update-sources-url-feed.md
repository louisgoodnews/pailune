---
id: STORY-032
type: story
title: "Non-Nexus update sources (URL feed)"
status: backlog
resolution: null
priority: medium
epic: EPIC-021
milestone: MS-006
blocked_by: [STORY-029]
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-032: Non-Nexus update sources (URL feed)

## Summary

Only Nexus mods can be checked for updates. Add a URL feed, following the Nexus update pattern.

## Acceptance criteria

- [ ] A mod can point at a URL feed for updates.
- [ ] Downloads are confirmed and hashed before staging.
- [ ] Failures are reported per mod.

## Resolution

Not started.

## Notes

Main risk: Untrusted downloads. Require confirmation and a hash.

Depends on: STORY-029 (requirements metadata).

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
