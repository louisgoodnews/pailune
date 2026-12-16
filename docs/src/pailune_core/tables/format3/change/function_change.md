# `change`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/change.rs:13`
- **Visibility:** `pub(crate)`

## Purpose

Turns one format-3 intent into the byte changes it stands for. An `old`/`new` pair of hex strings is a raw replacement: the old bytes must occur exactly once in the record and the new bytes must be the same length. Otherwise the intent must be a `set` on a field of a verified layout. Its target fields are resolved, each must be editable, and the new value is encoded.

## Parameters or fields

- `layout`: the record's table layout, or the reason there is none. Raw replacements do not need one.
- `body`: the table body bytes.
- `record`: the record the intent applies to.
- `i`: the intent.

## Returns

The changes to apply, each anchored at an offset in the body.

## Errors

A message string, for each intent that cannot be applied: a length change in a raw replace, bytes not found or not unique, an unsupported operation, a missing layout or field, a field whose layout is not proven yet, or a value that cannot be encoded.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
