# `fourcc`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:34`
- **Visibility:** `pub(super)`

## Purpose

Converts a four-byte FourCC code to the `u32` form that DDS headers store.

## Parameters or fields

- `code`: the four ASCII bytes, such as `b"DXT5"`.

## Returns

The code read as a little-endian `u32`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
