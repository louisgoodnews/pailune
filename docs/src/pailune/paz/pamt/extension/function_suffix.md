# `suffix`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/paz/pamt/extension.rs:14`
- **Visibility:** pub(crate)

## Purpose

Returns the file-name suffix for an extension ID. ID 8 is `.staticinfobody` and ID 9 is `.staticinfoheader`. Any other ID gives a placeholder `.#N` so that paths stay distinct. Their real extensions are not yet mapped.

## Parameters or fields

- `id`: the extension ID from the record flags.

## Returns

The suffix as an owned `String`.

## Errors

None. Unknown IDs return the placeholder.

## Example

Illustrative only: `suffix(8)` is `".staticinfobody"`; `suffix(3)` is `".#3"`.

## Notes

- Called by the PAMT parser for current-layout records. See [id_of](function_id_of.md).
