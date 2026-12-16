# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/run.rs:50`
- **Visibility:** `pub`

## Purpose

Applies a patch file to a base text. A file whose name ends in `.merge` is merged with `merge::merge`. Any other file is read as an operations patch and applied with `apply_ops`.

## Parameters or fields

- `base`: the XML text.
- `file_name`: the patch file name.
- `patch`: the patch text.

## Returns

The outcome.

## Errors

The error text from `parse_patch` when the operations patch cannot be read.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
