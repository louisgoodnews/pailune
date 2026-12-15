# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/parse.rs:15`
- **Visibility:** `pub`

## Purpose

Parses a group index into its `.paz` list and its files. It checks the index checksum first, then decodes the folders and the file records. Each file's virtual path is built from its folder and name, with the extension suffix added for the current name-trie layout, and is stored in lowercase.

## Parameters or fields

- `group`: the pack group folder name, for example `0008`, or empty when unknown. It decides the suffixes of extension IDs, which are local to each group.
- `data`: the bytes of the `0.pamt` file.

## Returns

A `Pamt` with the checksum, the unknown header field, the `.paz` list, and a map from virtual path to `FileRecord`.

## Errors

`PailuneError::Archive` for a checksum mismatch or a file range that is out of bounds; reader and name-resolution errors for a truncated or malformed index.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
