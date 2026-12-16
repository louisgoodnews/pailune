# `pretty`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/format.rs:6`
- **Visibility:** `pub`

## Purpose

Pretty-prints a JSON document with two-space indent, keeping the key order and ending with a newline.

## Parameters or fields

- `root`: the document.

## Returns

The formatted text. Cannot fail; a value that cannot be serialised becomes an empty string plus the newline.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
