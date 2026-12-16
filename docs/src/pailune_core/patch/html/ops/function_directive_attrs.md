# `directive_attrs`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/ops.rs:22`
- **Visibility:** private

## Purpose

Reads the `key="value"` pairs of a comment directive, by parsing them as the attributes of an empty element.

## Parameters or fields

- `text`: the directive's text after its name.

## Returns

The name and value of each attribute, in order. Empty when the text does not parse.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
