# `resolve`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/resolve.rs:17`
- **Visibility:** `pub`

## Purpose

Resolves the intents for one table file into byte changes. It checks the table against its layout, indexes the records by key and by name, and then finds each intent's records and applies it. An intent that matches no record, or more than one record when no key is given, is reported and skipped; the other intents still apply.

## Parameters or fields

- `table_file`: the table's virtual path, used to find its layout.
- `header`: the table header bytes.
- `body`: the table body bytes.
- `intents`: the intents to resolve.

## Returns

The changes that can be applied, and one message for each intent that failed.

## Errors

A failed layout check is not an error here: the intents are then only resolved for raw `old`/`new` changes. A header or body that cannot be parsed returns its error message as the only failure.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
