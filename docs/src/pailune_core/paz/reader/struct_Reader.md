# `Reader`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/reader.rs:6`
- **Visibility:** `pub`

## Purpose

A bounds-checked little-endian cursor over a byte slice. Every read fails with an error, and never panics, when it would pass the end of the data.

## Parameters or fields

- `data`: the bytes being read.
- `pos`: the current read offset.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
