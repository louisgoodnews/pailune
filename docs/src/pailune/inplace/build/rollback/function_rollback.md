# `rollback`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/inplace/build/rollback.rs:18`
- **Visibility:** `pub`

## Purpose

Puts a recorded in-place version back into the game folder, so the game runs that version's index files. It returns the archive links the caller must deploy, because the index files point at archives that only exist as links. This is STORY-026: the rollback reuses the store's restore path rather than a second one.

## Parameters or fields

- `game_dir`: the game folder that receives the index files.
- `store`: the in-place store (`<data>/game-backup`); the base and other versions are only read.
- `number`: the version to restore, 1 or higher.

## Returns

A `Vec<LinkOp>` with one entry per archive of the version: the source is the stored archive, the target is its path under `game_dir`. The base and the version history are unchanged.

## Errors

- `PailuneError::Invalid` when `number` is 0 (the base comes back by unlinking), or when a stored archive is missing or its hash differs from the manifest. Both checks run before anything is written.
- The store's errors when the version manifest or a stored index copy is unreadable or damaged.

## Example

```rust
// Illustrative only: the job task calls this after confirmation.
let ops = pailune::inplace::rollback(&game_dir, &store, 2)?;
```

## Notes

- Used by the job in [inplace_rollback](../../../jobs/tasks/deploy/inplace_rollback/function_rollback_inplace.md).
- Restores the index files with `Store::restore`; see the store's `restore` for the copy checks.
- Tests: `src/inplace/tests/rollback.rs`.
