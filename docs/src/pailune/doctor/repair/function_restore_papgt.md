# `restore_papgt`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:104`
- **Visibility:** private

## Purpose

Restores `meta/0.papgt` from its snapshot when `papgt_refusal` allows it, and otherwise reports why it was skipped.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
