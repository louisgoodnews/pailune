# `xml_ops`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/xml_ops.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Reads the operations of an `<xml-patch>` document. Each child element names its target with `target`, `at`, or `find` and `key`, and its action with its element name: `set`, `unset`, `insert`, `add` or `append`, `insert-before`, `insert-after`, `replace`, or `delete` or `remove`. A `set` with an attribute name sets that attribute. A `set` without one sets every attribute that is not a reserved name.

## Parameters or fields

- `text`: the patch text.

## Returns

The operations in order.

## Errors

A message string when there is no `<xml-patch>` element, a child has no target, `<unset>` has no attribute, or the element name is unknown.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
