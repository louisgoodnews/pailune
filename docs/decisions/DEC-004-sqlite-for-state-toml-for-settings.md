# DEC-004: SQLite for state, TOML for settings

- **Status:** accepted
- **Formerly:** D-04 in `docs/decisions.md` (same number; code and docs may still cite D-04)

**Decision.** Settings a user may edit by hand go to `config.toml`; everything Pailune manages
(mod list, links, profiles, journal) goes to SQLite.
**Why.** TOML is readable and diffable; SQLite gives transactions, concurrent access from job
threads (WAL) and online backups. Splitting them keeps a broken hand edit from touching state.
