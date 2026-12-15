# `index_crc`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/scan.rs:37`
- **Visibility:** `pub(super)`

## Purpose

Returns the checksum recorded in the `0.pamt` of an archive group folder, or `None` when the file is missing or does not parse.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
