---
id: STORY-036
type: story
title: "State the CI matrix and Deck status in the docs"
status: backlog
resolution: null
priority: low
epic: EPIC-014
milestone: MS-005
blocked_by: []
blocks: []
relates_to: [STORY-008]
duplicate_of: null
references: [docs/decisions/DEC-023-keep-windows-macos-and-deck-deferred.md, .github/workflows/ci.yml, docs/research/owner-decisions-2026-12-15.md]
commits: []
pull_requests: []
labels: [documentation, platform]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-036: State the CI matrix and Deck status in the docs

## Summary

DEC-023 keeps Windows, macOS and Steam Deck deferred. The docs should say what the CI matrix does, and
what has not been tested.

## Acceptance criteria

- [ ] The user guide or the contributing guide says the Windows and macOS CI jobs compile only, and their test step does not gate.
- [ ] Release artifacts from CI are described as not tested in game.
- [ ] Steam Deck is described as Linux via Proton, untested on Deck.

## Resolution

Not started.

## Notes

Whether the CI test step should gate is the owner's decision and is outside this story.
