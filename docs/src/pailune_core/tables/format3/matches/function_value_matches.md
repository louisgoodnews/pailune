# `value_matches`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/matches.rs:9`
- **Visibility:** private

## Purpose

Whether an actual field value satisfies an expected value. Numbers match when they are equal as integers, unsigned integers, or floats within 1e-6. An expected array matches when any of its items does.

## Parameters or fields

- `actual`: the value read from the record.
- `expected`: the value named by the `match` clause.

## Returns

`true` when the values match. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
