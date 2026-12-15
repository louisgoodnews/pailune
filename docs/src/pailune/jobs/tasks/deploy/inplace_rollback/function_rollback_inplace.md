# `rollback_inplace`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/jobs/tasks/deploy/inplace_rollback.rs:25`
- **Visibility:** `pub`

## Purpose

Runs the `JobKind::RollBackInplace` job: restores in-place version `number` and deploys its archive links, so the game uses that version. It runs as an exclusive job, after the user confirmed.

## Parameters or fields

- `ctx`: the job context (database, paths, game location).
- `number`: the in-place version to restore.
- `confirmed`: must be `true`; set by the UI when the dialog is accepted.

## Returns

`JobOutput::Done` with a one-line summary, and a journal event of kind `Deploy`.

## Errors

- `Invalid` when not confirmed (see [require_confirmed](function_require_confirmed.md)).
- The game must be closed and valid (`require_game`).
- `Invalid` when mods are still linked: unlink all first.
- Errors from [rollback](../../../../inplace/build/rollback/function_rollback.md) and from the link deployment.

## Example

```rust
// Illustrative only: submitted by the UI after confirmation.
JobKind::RollBackInplace { number: 2, confirmed: true }
```

## Notes

- The links are recorded in the link database, so Unlink all removes them and restores the base.
- After the rollback the mod list is marked pending (`deployed_revision` is cleared), as with Unlink all.
- The base snapshot and the version history are not changed.
