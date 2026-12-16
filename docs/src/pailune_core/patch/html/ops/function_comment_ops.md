# `comment_ops`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/ops.rs:33`
- **Visibility:** `pub(super)`

## Purpose

Reads the operations written as comment directives: `@replace` (its content runs to the next `@end` comment), `@set-attr` (skipped without a name), and `@add-class`. Other directives are ignored.

## Parameters or fields

- `patch`: the patch text.

## Returns

The operations, in order of appearance.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
