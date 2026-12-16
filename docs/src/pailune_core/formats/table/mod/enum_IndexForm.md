# `IndexForm`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:15`
- **Visibility:** pub

## Purpose

Which index form a table header uses.

## Parameters or fields

- `Legacy`: `count` then `count × (key + u32 offset)`; the body record carries the name.
- `Installed`: `count` then `count × (key | u32 name_len | name | u32 offset | u32 size)`; names live only in the index.

## Notes

Chosen per table by `parse_index`: the installed form is tried first and must validate against the body; the legacy form is the fallback. See `docs/paz-format.md` §10.1.
