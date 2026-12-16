# `Row`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:25`
- **Visibility:** `pub(crate)`

## Purpose

One record of a table index, in body order.

## Parameters or fields

- `offset`: record start in the body.
- `offset_at`: header position of the offset field.
- `size`: record length in the body (installed form; `0` for the legacy form).
- `size_at`: header position of the size field, `None` for the legacy form.
- `name`: name from the header (installed form; empty for the legacy form).

## Notes

Rows are kept sorted by `offset`. Their header positions let `rewrite_index` patch offsets and sizes in place.
