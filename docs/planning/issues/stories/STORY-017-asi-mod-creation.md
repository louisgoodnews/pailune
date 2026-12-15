---
id: STORY-017
type: story
title: "ASI mod creation"
status: done
resolution: completed
priority: high
epic: EPIC-015
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/audit.md, docs/board.md]
commits: []
pull_requests: []
labels: [legacy-import, owner-request]
created: 2026-10-25
updated: 2026-12-15
---

# STORY-017: ASI mod creation

## Summary

Scaffold, build, deploy and debug ASI plugins from Pailune: project templates, a build that works on Linux, the test loop with the game and its log, packaging. Pailune provides the tooling; what a plugin hooks is the author's work (Pailune never analyses the game's protected code).

## Acceptance criteria

- [x] ASI mod creation (L (research first))

## Resolution

Delivered, recorded in docs/board.md: B-17 ASI mod creation (D-15): research and decision record ([`docs/research/asi-mods.md`](docs/research/asi-mods.md), D-15), expanded scaffolding templates for Rust `cdylib` and C++ MinGW projects with memory pattern scanning (`find_pattern` / `FindPattern`), 

## Notes

Legacy ID B-17 from docs/audit.md (addendum). Size L (research first).
