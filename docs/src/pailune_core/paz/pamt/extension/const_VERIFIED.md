# `VERIFIED`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/extension.rs:18`
- **Visibility:** private

## Purpose

The `(group, ID, suffix)` rows that Pailune maps to a real file suffix on the installed game. Each row is a pack group, the extension ID in that group, and the suffix. The rows are of two kinds: table files of group `0008` (IDs 8 and 9 are `.staticinfobody` and `.staticinfoheader`) and rows whose suffix decrypts the group's entries (for example `.xml`, `.pami`). Pairs not listed stay placeholders.

## Parameters or fields

Each row is `(group, id, suffix)`: the pack group's folder name, the extension ID from the record flags, and the suffix appended to the stem.

## Returns

Not applicable.

## Errors

Cannot fail.

## Example

Illustrative only: the row `("0008", 9, ".staticinfoheader")` makes `iteminfo` in group 0008 resolve to `iteminfo.staticinfoheader`.

## Notes

- Used by [suffix](function_suffix.md). The IDs are local to a group, so every row names its group.
- Evidence per row (decrypt counts, DDS magic, the PATHC match for group 0012) is in `docs/paz-format.md` §5.2.1.
