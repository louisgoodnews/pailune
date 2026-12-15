# DEC-011: Deployment per platform

- **Status:** accepted
- **Formerly:** D-11 in `docs/decisions.md` (same number; code and docs may still cite D-11)

**Context.** Windows and macOS became goals (2026-10-26). D-01 relies on Unix symlinks; on
Windows they need Developer Mode or administrator rights.
**Decision (2026-10-26).** One journaled deployment model; the platform layer places each file
as a symlink where possible, else (Windows) a hard link, else a copy, and reports which.
Symlinks prove ownership by their target. Hard links and copies get a **stamp** (size and
modification time) journaled right after placing; unlink removes them only while the stamp
still matches, so files changed by the game or the user are never deleted. If a run stopped
between placing and stamping, identical content to the staged file counts as ours — except
when the planned `.bak` rename had not happened yet, since the file is then the original.
**Verified.** Forced copies and hard links on Linux: exact revert, changed copies left alone,
and the crash test interrupts at every journal write for symlinks and copies.
**Trade-off.** Copies use disk space and do not follow later staging changes until the next
Apply (which redeploys anyway).
