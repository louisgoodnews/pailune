# `compound`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:17`
- **Visibility:** private

## Purpose

Reads one compound selector from its text. A `*` tag is the same as no tag.

## Parameters or fields

- `text`: the compound selector text.

## Returns

The parsed `Compound`. Cannot fail; unreadable parts are dropped.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
