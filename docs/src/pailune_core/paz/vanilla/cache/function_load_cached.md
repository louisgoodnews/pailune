# `load_cached`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/vanilla/cache.rs:16`
- **Visibility:** `pub`

## Purpose

Loads the vanilla table like `load`, but reuses the last result while nothing it read has changed. Scanning every index of the game takes seconds, so the last result is kept in a process-wide cache keyed by `CacheKey`.

## Parameters or fields

- `game_dir`: the installed game folder.
- `papgt_bytes`: the bytes of `0.papgt`.
- `wanted`: the files the build needs.

## Returns

The vanilla table, either freshly loaded or from the cache.

## Errors

The errors of `load` when the cache misses.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
