# `Rule`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/types.rs:5`
- **Visibility:** `pub(super)`

## Purpose

One top-level CSS rule, with its exact source text so that unchanged rules are written back as they were.

## Parameters or fields

- `selector`: the whitespace-normalised selector.
- `body`: the text between the braces.
- `raw`: the whole rule as it appears in the source.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
