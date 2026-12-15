# `unlink_orphans`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:91`
- **Visibility:** private

## Purpose

Unlinks the recorded links in `targets` whose source is still missing, and keeps every other record.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
