# `operations`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/ops.rs:11`
- **Visibility:** private

## Purpose

Reads the operations of a CSS patch file: mode directives such as `@merge`, `@replace` and `@add`, `@remove` for a selector, and the rules that follow them. Directives are read from comments.

## Parameters or fields

- `patch`: the patch text.
- `default`: the mode to use before any directive.

## Returns

The operations, in file order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
