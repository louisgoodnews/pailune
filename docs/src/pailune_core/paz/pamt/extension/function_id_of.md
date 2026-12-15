# `id_of`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/extension.rs:23`
- **Visibility:** pub(crate)

## Purpose

Reads the extension ID from bits 8 to 11 of a file record's `flags` on the current index layout, where the name trie holds only the stem.

## Parameters or fields

- `flags`: the record's u16 flags.

## Returns

The four-bit extension ID.

## Errors

Cannot fail.

## Example

Illustrative only: `id_of(0x0902)` is `9`, the `.staticinfoheader` ID.

## Notes

- Evidence: in group 0008, 136 stems appear with exactly IDs 8 and 9, and their body and header sizes match the table layout.
- Used with [suffix](function_suffix.md).
