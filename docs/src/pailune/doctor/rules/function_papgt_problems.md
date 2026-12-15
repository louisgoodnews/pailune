# `papgt_problems`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/rules.rs:70`
- **Visibility:** `pub`

## Purpose

Lists where a `0.papgt` table disagrees with the group indexes on disk. An optional group that is absent is not a problem.

## Parameters

- `table`: the parsed `0.papgt`.
- `disk_crc`: the checksum of a group's `0.pamt`, or `None` when it is missing or unreadable.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
