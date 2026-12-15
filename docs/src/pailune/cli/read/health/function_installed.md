# `installed`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/cli/read/health.rs:61`
- **Visibility:** private

## Purpose

Resolves the game paths and checks that the game directory is set up. Shared by the health check and its dry run, so both refuse in the same way.

## Returns

The resolved `SteamInfo` when the game status is `Ready`.

## Errors

Returns `Invalid` when the game directory is not set up; the message says to set it in Settings first.

## Notes

Part of the `doctor` command. See `docs/src/pailune/cli/read/health/function_health.md`.
