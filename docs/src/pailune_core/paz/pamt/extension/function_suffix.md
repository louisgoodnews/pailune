# `suffix`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/extension.rs:46`
- **Visibility:** pub(crate)

## Purpose

Returns the file-name suffix for an extension ID in a pack group. The ID is local to a group, so the same ID names different files in different groups. Only the rows in [VERIFIED](const_VERIFIED.md) get a real suffix, for example ID 8 in group `0008` is `.staticinfobody`. Any other pair gives a placeholder `.#N` so that paths stay distinct.

## Parameters or fields

- `group`: the pack group's folder name, for example `0008`. Empty when unknown, which gives placeholders only.
- `id`: the extension ID from the record flags, from [id_of](function_id_of.md).

## Returns

The suffix as an owned `String`.

## Errors

None. Unmatched pairs return the placeholder.

## Example

Illustrative only: `suffix("0008", 8)` is `".staticinfobody"`; `suffix("0014", 9)` is `".#9"`.

## Notes

- Called by the PAMT parser for current-layout records.
- The evidence for each row is in `docs/paz-format.md` §5.2.1.
