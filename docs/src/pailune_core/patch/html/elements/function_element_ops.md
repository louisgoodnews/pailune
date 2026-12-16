# `element_ops`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/elements.rs:10`
- **Visibility:** `pub(super)`

## Purpose

Reads the operations written as elements of an `<html-patch>` root, such as `<set>`, `<remove>`, `<replace>`, `<inner>`, `<append>`, `<prepend>`, `<before>` and `<after>`. The target is the `at` or `selector` attribute. A `<set class>` whose tokens all start with `+` or `-` is a class change, and other `<set>` attributes set attributes.

## Parameters or fields

- `patch`: the patch text.

## Returns

The operations, in document order. Unknown element names give no operation.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
