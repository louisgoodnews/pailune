# `string_table`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:25`
- **Visibility:** private

## Purpose

The string table for a given group count, if the file fits that count exactly.

## Parameters or fields

- `data`: the file.
- `count`: candidate N.

## Returns

The string table bytes, or `None`.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Three checks: the table ends exactly where the trailer would leave the file, the size field is in range, and every name offset lands on a NUL-terminated name.
