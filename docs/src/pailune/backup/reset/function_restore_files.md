# `restore_files`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/backup/reset.rs:29`
- **Visibility:** `pub(crate)`

## Purpose

Copies the named `meta/` files back from their `.bak` copies. Files without a `.bak`, and files that are symlinks into staging, are skipped.

## Parameters

- `info`: resolved game paths.
- `names`: file names inside `meta/`, such as `0.papgt`.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
