# `orphan_links`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/rules.rs:26`
- **Visibility:** `pub`

## Purpose

Returns one `OrphanLink` per recorded link whose staged source does not exist.

## Parameters

- `links`: the recorded links.
- `source_exists`: answers whether a source exists; passed in so the rule does no I/O.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
