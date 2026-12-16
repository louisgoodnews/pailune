# `encode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/value/encode.rs:7`
- **Visibility:** `pub`

## Purpose

Encodes a format-3 `new` value into the bytes of a field of a given size. Lists are written as a `u32` count followed by the encoded elements. Integers are checked against their size. Hex strings are written as-is, and only when they have the field's size.

## Parameters or fields

- `field`: the field to write.
- `size`: the number of bytes the field occupies.
- `new`: the JSON value from the intent.

## Returns

The bytes to write in place of the field's current bytes.

## Errors

A message string when the size is not one the shipped layouts use, the value does not fit the field, its type does not match the field's meaning, or a hex value has the wrong length.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
