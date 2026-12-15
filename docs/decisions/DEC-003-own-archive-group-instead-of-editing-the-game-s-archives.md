# DEC-003: Own archive group instead of editing the game's archives

- **Status:** accepted
- **Formerly:** D-03 in `docs/decisions.md` (same number; code and docs may still cite D-03)

**Context.** Most content lives in PAZ archives. Other tools rewrite them in place.
**Decision.** Build Pailune's own group (`0100`) from mod files and a rebuilt `meta/0.papgt` that
lists it first; deploy both as symlinks. Verified in game: the first listed group wins.
**Why.** The game's archives stay untouched, so unlinking restores vanilla byte for byte and game
updates cannot be corrupted by modded archives.
