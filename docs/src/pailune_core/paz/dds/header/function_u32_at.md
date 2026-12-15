# `u32_at`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:27`
- **Visibility:** `pub(super)`

## Purpose

Reads a little-endian `u32` at a byte offset of a DDS header.

## Parameters or fields

- `data`: the bytes to read.
- `off`: byte offset of the first of the four bytes.

## Returns

The `u32` value.

## Errors

`PailuneError::Archive` when the four bytes lie outside `data`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
