# `xml_target`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/json.rs:50`
- **Visibility:** `pub(super)`

## Purpose

Reads the target of an `<xml-patch>` operation element. A `target` attribute is an XPath. `at` is read as `#id`, `.class` or an XPath. `find` with `key` names a tag and its identity value.

## Parameters or fields

- `op`: the operation element.

## Returns

The target, or `None` when the element names none.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
