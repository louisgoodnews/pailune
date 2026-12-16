# `classes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/elements.rs:57`
- **Visibility:** `pub(super)`

## Purpose

Applies `+add` and `-remove` tokens to a class attribute. An added class already present is not repeated.

## Parameters or fields

- `current`: the current class attribute, or `None`.
- `changes`: the tokens, such as `+a -b`.

## Returns

The new class attribute, tokens separated by single spaces.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
