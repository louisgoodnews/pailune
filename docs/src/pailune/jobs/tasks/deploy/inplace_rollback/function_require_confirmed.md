# `require_confirmed`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/jobs/tasks/deploy/inplace_rollback.rs:15`
- **Visibility:** private (`pub(super)`)

## Purpose

Guards the in-place rollback job so that it never runs without the user's confirmation. The job is exclusive and rewrites the game's index files, so a missing confirmation must stop it before it touches anything.

## Parameters or fields

- `confirmed`: `true` only when the UI's confirmation dialog was accepted.

## Returns

`Ok(())` when `confirmed` is `true`.

## Errors

`PailuneError::Invalid` ("the rollback needs confirmation before it runs") when `confirmed` is `false`.

## Example

```rust
// Illustrative only.
assert!(require_confirmed(false).is_err());
```

## Notes

- Called first by [rollback_inplace](function_rollback_inplace.md).
- Tests: `src/jobs/tasks/deploy/tests/inplace_rollback.rs`.
