# `stray_entry`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/rules.rs:42`
- **Visibility:** `pub`

## Purpose

Decides whether a game-directory entry that no record accounts for is a finding. Recorded entries are never stray; an unrecorded dangling symlink is a `DanglingLink`; an unreferenced `.bak` file is a `StaleBak`.

## Parameters

- `entry`: the walked entry.
- `recorded`: link targets of the manifest.
- `referenced`: `.bak` paths the manifest names.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
