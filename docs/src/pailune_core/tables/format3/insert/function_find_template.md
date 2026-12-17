# `find_template`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert.rs:87`
- **Visibility:** private

## Purpose

Finds the template record of a `new_record` intent. A key is matched first, then a name; the first match wins.

## Parameters or fields

- `all`: the records of the table, in body order.
- `template`: the key or name to match.

## Returns

The matching record.

## Errors

No record matches the template.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
