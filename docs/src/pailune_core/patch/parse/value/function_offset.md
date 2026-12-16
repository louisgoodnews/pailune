# `offset`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/value.rs:12`
- **Visibility:** `pub`

## Purpose

Reads a byte offset from a JSON value. Accepted forms are an integer, a `0x` hex string, a decimal string, or a bare hex string.

## Parameters or fields

- `value`: the JSON value.

## Returns

The offset.

## Errors

`PailuneError::Invalid` for a negative number, a non-numeric value, or a string that does not parse.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
