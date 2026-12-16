# `Intent`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/intent.rs:7`
- **Visibility:** `pub`

## Purpose

One intent of a format-3 file: a change to one record, named by its name or key, and optionally by a `match` clause.

## Parameters or fields

- `entry`: the record name.
- `key`: the record key.
- `field`: the field path to change.
- `op`: the operation; only `set` is applied.
- `new`: the new value.
- `old`: hex bytes to find in the record, for a raw replacement.
- `matches`: a `match` clause that selects records by field values. Format 3.1; the matching is in `filter_by_matches`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
