# `GameTables`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/source.rs:12`
- **Visibility:** `pub`

## Purpose

The game's data tables as the patch checks use them: it reads tables from the archives and resolves format-3 intents with the table rules. It is the only implementation of [`TableSource`](../../../pailune_core/formats/source/trait_TableSource.md).

## Parameters or fields

A unit struct with no fields. Its behaviour comes from the `TableSource` implementation.

## Returns

Not applicable: the methods of `TableSource` return the values.

## Errors

Not applicable: the methods of `TableSource` return or report their own errors.

## Example

```rust
let dry = crate::patch::dry_run::check_mod(game_dir, &json, &crate::tables::GameTables);
```

## Notes

Lives in `tables` because it needs the table readers and the format-3 resolver. Callers in the UI pass `&GameTables` to `check_mod`, which keeps `patch` free of any `tables` path.
