# `SHIFT`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/extension.rs:5`
- **Visibility:** pub(crate)

## Purpose

Bit position of the extension ID inside a file record's `flags` on the current index layout.

## Parameters or fields

Not applicable.

## Returns

Not applicable.

## Errors

Cannot fail.

## Example

Illustrative only: `(0x0802 >> SHIFT) & MASK` is `8`, the `.staticinfobody` ID.

## Notes

- Used by [id_of](function_id_of.md).
