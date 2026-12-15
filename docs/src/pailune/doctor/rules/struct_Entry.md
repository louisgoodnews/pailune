# `Entry`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/doctor/rules.rs:13`
- **Visibility:** `pub`

## Purpose

What the scan knows about one entry of the game directory, so that the stray-entry rule needs no I/O.

## Fields

- `path`: location of the entry.
- `symlink`: the entry is a symbolic link (not followed).
- `file`: the entry is a regular file (not followed).
- `resolves`: for a symbolic link, its target exists.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
