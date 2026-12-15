# `undeploy_links`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/symlink/undeploy.rs:106`
- **Visibility:** `pub`

## Purpose

Reverts the given link records, newest first, and removes them from the list. Used by `undeploy` for every record and by the health check for chosen records. Directories are left to the caller.

## Parameters

- `links`: the records to revert; emptied as they are reverted.
- `journal`: receives each reverted target.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
