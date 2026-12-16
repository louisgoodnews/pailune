# `count_at`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:54`
- **Visibility:** private

## Purpose

Reads a table index's record count from the first `width` bytes of a header.

## Parameters or fields

- `header`: the index bytes.
- `width`: 1, 2 or 4 bytes; any other value is read as 4.

## Returns

`Some(count)`, or `None` when the header is shorter than `width`.

## Notes

None
