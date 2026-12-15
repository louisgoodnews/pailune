# `doctor_repair`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/cli/engine/doctor.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Runs `pailune doctor --repair --yes` on the headless engine. It takes the instance lock the engine already holds, loads the recorded links, scans, and repairs through `doctor::repair` with the write-ahead `DbJournal` and the undeploy rules. Afterwards it marks the deployment as not current when links were removed, and writes one line to the mod journal.

## Parameters

- `app`: the application of the engine; its database connection and configuration are used.
- `confirmed`: the global `--yes` flag. `false` is refused before anything is read.

## Returns

A report with the repair summary as text, and `unlinked` and `orphans_found` counts as data.

## Errors

- `Invalid` when `confirmed` is false (from `doctor::confirm`).
- `Invalid` when the game is running or the game directory is not set up (from `jobs::tasks::require_game`).
- Database and file errors from the repair itself. The journal keeps every record not yet reverted, so the next run continues.

## Notes

Only the `--yes` path reaches this function; the dry run is read-only and goes through `cli/read/health.rs`. Unlike the window's unlink job, this does not restore the game's original files: a repair only touches orphan links and `0.papgt`. See `docs/src/pailune/doctor/repair/function_repair.md` and STORY-027.
