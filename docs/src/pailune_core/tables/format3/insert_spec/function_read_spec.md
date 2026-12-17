# `read_spec`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert_spec.rs:31`
- **Visibility:** `pub(super)`

## Purpose

Reads a `new_record` intent into its parts. The intent's `new` holds the whole object: `template_key` (or `source_key`, or the intent's `key`), `template` (or the intent's `entry`), `new_key`, `new_name` and `patches`.

## Parameters or fields

- `i`: the intent.

## Returns

The spec.

## Errors

No template, no `new_key`, no `new_name`, or patches that are not a list of `{field, new}`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
