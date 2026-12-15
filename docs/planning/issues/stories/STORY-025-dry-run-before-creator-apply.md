---
id: STORY-025
type: story
title: "Dry run before Creator Apply"
status: done
resolution: completed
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

- [x] Apply shows every change and its check result before it deploys.
- [x] A change the game would refuse blocks Apply with a reason.
- [x] The dry run only reads files.

## Resolution

Creator Apply now runs the existing JSON dry run (`check_mod` in `src/patch/dry_run/`) on the staged `.field.json` files before anything is registered or deployed. The check lives in `src/ui/actions/creator/check.rs` and is read only: it reads the staged files and the game archives or game files, and never writes. A refused change (`refusal`) blocks Apply, and the status line names the file and the reason. A clean check opens the existing confirmation dialog (`Confirm::ApplyCreator`), which lists every change with its result (`ok`, `refused`, or `not checked`). Only the confirmation deploys, through `CreatorAction::ApplyGraphConfirmed`, which runs the check again first. Tests are in `src/ui/actions/creator/check/tests.rs` (refused blocks with a reason, clean passes, no writes) and `src/ui/tests/creator.rs` (Apply asks first, then deploys).

Left open: staging is written before the confirmation, so a cancelled Apply leaves the staged folder rewritten (the game is not changed). The Test (Launch) button now stops at the confirmation and no longer launches, so the user launches after deploying. A Creator field change needs its table in the game archives, so a game without the table refuses it. The tests use temp folders only; no run against a real installed game was made.

## Notes

Main risk: Low, because the dry run only reads.

Depends on: STORY-024 is optional.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
