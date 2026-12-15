# `Vanilla`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/vanilla/types.rs:18`
- **Visibility:** `pub`

## Purpose

The vanilla group table, together with the storage flags and locations of the vanilla files that a build needs.

## Parameters or fields

- `papgt`: the parsed vanilla `0.papgt`.
- `located`: wanted virtual path to the group name and record. The first group in table order wins.
- `flags`: the flags of each vanilla entry that the overlay replaces.
- `by_extension`: the most common flags per file extension, used for brand-new files.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
