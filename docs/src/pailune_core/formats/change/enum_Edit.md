# `Edit`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/change.rs:18`
- **Visibility:** `pub`

## Purpose

What a change does to the bytes.

## Parameters or fields

- `Replace { original, patched }`: replace bytes. `original`, when given, is checked first.
- `Insert { bytes }`: insert bytes. Not allowed inside table bodies.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
