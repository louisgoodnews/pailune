# `Edit`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/types.rs:5`
- **Visibility:** `pub`

## Purpose

A change to a text: the bytes from `start` to `end` are replaced by `text`. An insertion has `start` equal to `end`.

## Parameters or fields

- `start`, `end`: the byte range to replace.
- `text`: the replacement.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
