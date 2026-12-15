# DEC-013: Pailune also creates mods (accepted 2026-10-26)

- **Status:** accepted
- **Formerly:** D-13 in `docs/decisions.md` (same number; code and docs may still cite D-13)

**Context.** The vision listed "editing mods" as a non-goal. Pailune since gained what mod
authors need most: a verified reader for the game's archives and data tables, derived table
layouts, byte-checked patching and a JSON editor. The owner asked for mod creation.
**Decision.** Pailune is a mod manager *and* a modding tool. Creation starts with JSON mods
(B-16, built on the table reader and layouts), then ASI plugins (B-17, tooling around the
author's own code). The installed game stays read-only; created mods are ordinary staged mods
and deploy through the same journaled path.
**Limits.** No analysis of the game's protected code (unchanged); no bundling of game data or
third-party schemas into created mods beyond the changed bytes.
**Supersedes** the "Editing mods" non-goal in [vision.md](vision.md).
