# `u32_at`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:7`
- **Visibility:** `pub`

## Purpose

Reads a little-endian `u32` at a byte position and returns it as a `usize`.

## Parameters or fields

- `data`: the bytes to read.
- `at`: the byte position.

## Returns

The value, or `None` when the four bytes are not all there.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
