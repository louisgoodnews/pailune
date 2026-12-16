# `Anchor`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/change.rs:9`
- **Visibility:** `pub`

## Purpose

Where a change applies in a file.

## Parameters or fields

- `Offset(u64)`: an absolute byte offset, counted from the end of the patch's signature when it has one.
- `Entry { name, rel_offset }`: an offset from the end of a table record's name, found through the table index.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
