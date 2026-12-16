# `identity`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/target.rs:38`
- **Visibility:** `pub`

## Purpose

Returns the identity attribute of an element: the first of the `IDENTITY` names that it has, otherwise any attribute whose name ends in `_key`, `_id` or `_name`.

## Parameters or fields

- `element`: the element.

## Returns

The attribute name and its value, or `None` when the element has no identity attribute.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
