# `health`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/cli/read/health.rs:15`
- **Visibility:** `pub`

## Purpose

The `doctor` command: scans the game installation against the recorded links and reports every problem. Changes nothing.

## Errors

Returns `Invalid` when the game directory is not set up, because there is nothing to check.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
