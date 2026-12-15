# `confirm`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:30`
- **Visibility:** `pub`

## Purpose

Turns the user's `--yes` confirmation into a `Confirmed` value. `repair` takes that value, so this is the only gate between a dry run and a repair that changes the game directory.

## Parameters

- `confirmed`: whether the user passed `--yes`.

## Returns

`Confirmed` when `confirmed` is true.

## Errors

Returns `Invalid` with a message that says to repeat with `--yes`, when `confirmed` is false. Nothing is changed in that case.

## Notes

Part of the health check in `src/doctor/`. See `docs/src/pailune/doctor/repair/struct_Confirmed.md` and STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
