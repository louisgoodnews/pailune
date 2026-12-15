# DEC-019: Keep the data-table overlay question open until an in-game repeat

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner
- **Research:** [docs/research/owner-decisions-2026-12-15.md](../research/owner-decisions-2026-12-15.md) (recommendation adopted)
- **Items affected:** BUG-001, STORY-035, GAP-001
- **ADR:** none

## Question

Does table patching through the overlay route work in game on the current build?

## Options

1. Close it now, as the board says. 2. Keep it open until one logged in-game repeat on the current build. 3. Reopen it.

## Decision

Option 2. Close it only after one repeat of `local/test-mods/TESTING.md` on the current build, with the control result and the Apply log line recorded in `docs/paz-format.md`. Then align `board.md`, `priority-list.md` and BUG-001.

## Rationale

The repository disagrees with itself. The header-fix build is marked unverified in game, and the earlier run cited in the data file does not cover it.

## Consequences

BUG-001 stays open and critical. STORY-035 (more creator tables) waits for the result. Owner action: run the repeat.
