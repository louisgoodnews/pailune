# `Finding`

- **Kind:** enum
- **Crate:** `pailune`
- **Source:** `src/doctor/finding.rs:7`
- **Visibility:** `pub`

## Purpose

One problem the health check found in the game installation: an orphan link, a dangling link, a stale `.bak` file, or a `0.papgt` that disagrees with the archives.

## Variants

- `OrphanLink { target, source }`: a recorded link whose staged source is gone. Repairable.
- `DanglingLink { target }`: an unrecorded symlink that points nowhere. Reported only.
- `StaleBak { path, reason }`: a `.bak` no record refers to, or a metadata snapshot older than the game. Reported only.
- `PapgtMismatch { problems }`: `meta/0.papgt` cannot be read or disagrees with an index. Repairable.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
