# DEC-001: Symlinks instead of copies

- **Status:** accepted
- **Formerly:** D-01 in `docs/decisions.md` (same number; code and docs may still cite D-01)

**Context.** Mods must reach the game folder, and players must be able to undo that exactly.
**Decision.** Deploy every file as a symlink into staging; move shadowed originals to `.bak`.
**Why.** Undo is trivial and exact, staging stays the single source of truth, disk use does not
double, and links are easy to recognise. Proton/Wine follow symlinks.
**Trade-off.** Mods must stay in staging while deployed; tools that write into the game folder
can write through links (they then change the staged copy).
