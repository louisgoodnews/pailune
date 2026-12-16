# `layouts`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/registry.rs:10`
- **Visibility:** `pub`

## Purpose

Returns the shipped table layouts. The JSON is parsed once, on first use, and kept for the rest of the process.

## Returns

The layouts. Panics only if the embedded JSON is invalid, which is a build error.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
