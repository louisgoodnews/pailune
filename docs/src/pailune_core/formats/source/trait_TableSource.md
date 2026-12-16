# `TableSource`

- **Kind:** trait
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/source.rs:12`
- **Visibility:** `pub`

## Purpose

Gives the patch checks access to the game's data tables without `patch` depending on `tables`. `tables` implements it with `GameTables`, and the composition root passes that implementation to `check_mod`.

## Parameters or fields

- `read_table_raw(game_dir, stem)`: reads a table's header and body from archive group 0008. `stem` is the table's file name without its extension. Returns `(header, body)`.
- `resolve(table_file, header, body, intents)`: resolves format-3 intents against one table. Returns the changes they make and the messages for the intents that cannot be resolved.

## Returns

`read_table_raw` returns the bytes or the error from reading the archive. `resolve` returns both lists; either may be empty.

## Errors

`read_table_raw` returns the `PailuneError` raised while reading `0.pamt` or extracting the table. `resolve` reports failures in its message list and does not fail.

## Example

```rust
// Illustrative only: the dry run receives the implementation from the caller.
let dry = check_mod(game_dir, &json, &crate::tables::GameTables);
```

## Notes

Defined in `formats` so that `patch` and `tables` both depend on it and neither depends on the other. See [`GameTables`](../../../pailune_core/tables/source/struct_GameTables.md) and [`check_mod`](../../../pailune_core/patch/dry_run/mod/function_check_mod.md).
