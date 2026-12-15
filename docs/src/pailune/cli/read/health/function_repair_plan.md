# `repair_plan`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/cli/read/health.rs:36`
- **Visibility:** `pub`

## Purpose

The dry run of `pailune doctor --repair`. Scans the installation and lists the repairs that `--repair --yes` would make, one line each. Changes nothing, so it works while the window is open.

## Returns

A report whose text says how many repairs would run, or "Nothing to repair". Its data is the list of step sentences.

## Errors

Returns `Invalid` when the game directory is not set up, because there is nothing to check.

## Notes

The steps come from `doctor::plan`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
