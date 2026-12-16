# `filter_by_matches`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/matches.rs:33`
- **Visibility:** `pub(super)`

## Purpose

Keeps the records whose fields satisfy every predicate of a `match` clause. The `key` and `name` (or `entry`) predicates compare the record's own identity. Other predicates compare decoded layout fields. In a partial table, a field with no layout entry matches when the expected integer appears in the payload as a 4- or 8-byte value.

## Parameters or fields

- `layout`: the table layout, or the reason there is none.
- `body`: the table body bytes.
- `records`: the records to test.
- `pattern`: the `match` clause, a JSON object of predicates.

## Returns

The matching records, in their original order.

## Errors

A message string when the layout is missing, the pattern is not an object, the record does not fit the layout, or a predicate names a field that is not in a full table.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
