---
id: STORY-026
type: story
title: "In-place version rollback UI"
status: done
resolution: completed
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: [STORY-028]
relates_to: [EPIC-003]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-026: In-place version rollback UI

## Summary

The in-place route records version snapshots, but only the vanilla revert is wired. Let the user roll back to version N.

## Acceptance criteria

- [x] The user can pick an earlier version and restore it.
- [x] The base snapshot and the journal are kept.
- [x] The restore runs as an exclusive job and asks for confirmation first.

## Resolution

Delivered. Settings › Diagnostics › Game metadata backup lists the in-place versions, newest first, each with a "Roll back…" button that asks for confirmation. The rollback is a new `JobKind::RollBackInplace { number, confirmed }` (exclusive; refuses without confirmation, the game running, or mods still linked). `inplace::rollback` (`src/inplace/build/rollback.rs`) restores version N's index files through the store's existing restore path, checks every archive and copy before writing, and returns the archive links, which the job deploys through the link journal. The base and the version history are kept; the rollback saves no new version. Tests: `src/inplace/tests/rollback.rs` and `src/jobs/tasks/deploy/tests/inplace_rollback.rs`, temp-dir fixtures only.

## Notes

Main risk: Restoring archive indexes incorrectly. Confirm first, and run as an exclusive job.

Depends on: The in-place route (DEC-014).

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
