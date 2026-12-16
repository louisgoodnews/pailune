# `decode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/value/decode.rs:7`
- **Visibility:** `pub`

## Purpose

Decodes field bytes into a JSON value, by the field's meaning, shape and size. Structs and lists of structs become objects and arrays. Integers, references, hashes, floats, booleans and `vec3` values are decoded by their size. Strings are length-prefixed UTF-8. Anything else is returned as hex.

## Parameters or fields

- `field`: the field the bytes belong to.
- `bytes`: the field's bytes.

## Returns

The decoded JSON value. Values that do not fit their meaning fall back to hex, or to an error message for a float of the wrong size.

## Errors

A message string when a float or `vec3` does not have the size its meaning requires.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
