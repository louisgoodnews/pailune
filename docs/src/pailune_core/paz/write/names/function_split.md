# `split`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/names.rs:15`
- **Visibility:** `pub(super)`

## Purpose

Splits a virtual path into its folder and its file name at the last `/`. A path with no `/` has an empty folder.

## Parameters or fields

- `vpath`: the virtual path.

## Returns

`(folder, file_name)`, both borrowed from `vpath`. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
