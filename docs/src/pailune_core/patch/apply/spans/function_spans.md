# `spans`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/spans.rs:9`
- **Visibility:** `pub`

## Purpose

Lists the byte ranges that a patch's replacements cover in a file, with a label for each. Inserts, and changes whose anchor cannot be found, are left out.

## Parameters or fields

- `data`: the file bytes.
- `patch`: the patch.
- `header`: the table header, for table files.

## Returns

`(start, end, label)` for each replacement. Cannot fail; an empty list means the signature was not found.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
