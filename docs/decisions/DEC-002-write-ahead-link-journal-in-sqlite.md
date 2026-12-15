# DEC-002: Write-ahead link journal in SQLite

- **Status:** accepted
- **Formerly:** D-02 in `docs/decisions.md` (same number; code and docs may still cite D-02)

**Context.** A crash between moving an original and creating a link could lose track of files.
**Decision.** Record each link before creating it and forget it only after reverting it
(`symlink/journal.rs`, `db/links.rs`).
**Why.** Every possible on-disk state is covered by the journal, so the next unlink is exact.
Tested by interrupting a deploy after every journal write (`src/tests/crash.rs`).
