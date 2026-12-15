# `PapgtOutcome`

- **Kind:** enum
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:41`
- **Visibility:** `pub`

## Purpose

What happened to `meta/0.papgt` during a repair.

## Variants

- `Untouched`: no finding asked for it.
- `Restored`: restored from its metadata snapshot.
- `Skipped(String)`: left as it is; the text says what to do first.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
