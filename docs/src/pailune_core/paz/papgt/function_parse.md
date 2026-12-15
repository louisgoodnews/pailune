# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:53`
- **Visibility:** `pub`

## Purpose

Parses `0.papgt` in either layout. The legacy layout is used when its checksum holds. Otherwise the current layout is tried, and the legacy parse runs if the file does not have that shape either, so that its errors are returned.

## Parameters or fields

- `data`: the bytes of `0.papgt`.

## Returns

The parsed table, with `format` set to the layout that matched.

## Errors

The legacy parser's error when neither layout fits.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
