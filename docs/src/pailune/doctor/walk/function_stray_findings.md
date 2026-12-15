# `stray_findings`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/walk.rs:19`
- **Visibility:** private

## Purpose

Walks the game directory, skipping `meta/`, and returns a finding for every entry that no record accounts for. Unreadable entries are skipped on purpose.

## Parameters

- `game_dir`: the game installation root.
- `meta_dir`: the metadata folder, excluded from the walk.
- `manifest`: the recorded links.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
