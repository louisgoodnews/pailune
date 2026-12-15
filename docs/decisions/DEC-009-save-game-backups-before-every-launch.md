# DEC-009: Save-game backups before every launch

- **Status:** accepted
- **Formerly:** D-09 in `docs/decisions.md` (same number; code and docs may still cite D-09)

**Decision.** Copy the save folder synchronously right before starting the game.
**Why.** Saves are small (a few MB); a copy taken before every session makes a broken mod
recoverable at no noticeable cost, and doing it synchronously guarantees the copy predates the
game's first write.
