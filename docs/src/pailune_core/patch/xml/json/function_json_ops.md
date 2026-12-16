# `json_ops`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/json.rs:10`
- **Visibility:** `pub(super)`

## Purpose

Reads the operations of a JSON XML patch from its `operations` list. Each operation takes its target from `xpath`, `target` or `at`, and its action from `op`: `replace`, `add` or `append`, `add-before` or `insert-before`, `add-after` or `insert-after`, `remove` or `delete`, `set-attr`, or `remove-attr`.

## Parameters or fields

- `value`: the parsed JSON document.

## Returns

The operations in order.

## Errors

A message string when there is no `operations` list, an operation has no target, an attribute operation has no `attribute`, or the operation name is unknown.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
