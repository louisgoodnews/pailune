# `papgt_refusal`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:112`
- **Visibility:** private

## Purpose

Returns the reason `meta/0.papgt` must not be restored now, or `None` when it may be: links still deployed, no current snapshot, or a snapshot that fails the check.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
