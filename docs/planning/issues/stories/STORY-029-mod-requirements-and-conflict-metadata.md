---
id: STORY-029
type: story
title: "Mod requirements and conflict metadata"
status: done
resolution: completed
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

- [x] modinfo.json accepts requirements, additively.
- [x] A missing requirement warns and never blocks.
- [x] Existing mods still load unchanged.

## Resolution

Delivered the requirements part only.

- `modinfo.json` may list `requirements`: an array of mod names. Read by `src/mod_engine/requirements.rs`. Files without the key, or with a non-array value, load unchanged.
- A requirement is met when a mod of that name (ignoring case) is in the mod list. The conflict analysis job records the missing ones; the mod list shows a warning badge with the names on hover. Nothing in deploy or apply reads them.
- Tests in `src/mod_engine/tests/requirements.rs`, including an existing `modinfo.json` without the field loading unchanged.

Open (not in the acceptance criteria):
- Conflict metadata (declaring that a mod conflicts with another) is not implemented.
- Version constraints in requirements, and a check that a required mod is enabled, are not implemented. A disabled mod counts as present.
- The details panel does not list missing requirements; only the badge in the mod list shows them.

## Notes

Main risk: Schema change. Keep it additive and warn only.

Depends on: none

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
