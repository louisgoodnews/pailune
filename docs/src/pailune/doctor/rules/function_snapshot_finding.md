# `snapshot_finding`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/rules.rs:84`
- **Visibility:** `pub`

## Purpose

Returns a `StaleBak` finding when the `0.papgt` snapshot was made before the installed game version, and nothing otherwise.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
