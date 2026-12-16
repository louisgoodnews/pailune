# `select`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/mod.rs:18`
- **Visibility:** `pub`

## Purpose

Returns the elements that a target names, in document order and without duplicates. An `id` target matches the `id`, `Id` or `ID` attribute. A `class` target matches one word of the `class` attribute. A `find` target matches a tag whose identity attribute has the key. An XPath target is applied step by step.

## Parameters or fields

- `roots`: the top-level elements.
- `target`: the target.

## Returns

The matching elements.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
