# `scan`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/scan.rs:15`
- **Visibility:** `pub`

## Purpose

Gathers every finding from the game installation: orphan links, the `0.papgt` check, the metadata snapshot age and the stray-entry walk. Reads only.

## Parameters

- `info`: resolved game paths.
- `manifest`: the links Pailune recorded.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
