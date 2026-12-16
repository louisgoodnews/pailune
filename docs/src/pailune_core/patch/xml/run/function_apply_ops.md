# `apply_ops`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/run.rs:24`
- **Visibility:** `pub`

## Purpose

Applies operations one after another. Each operation selects its targets in the text that the earlier operations left. An operation with no targets is recorded in `missed`.

## Parameters or fields

- `base`: the XML text.
- `ops`: the operations.

## Returns

The outcome with the new text and the counts.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
