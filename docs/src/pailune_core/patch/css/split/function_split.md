# `split`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Splits CSS text into the top-level rules and the text between them. Comments and whitespace outside rules are kept in the gaps, so that unchanged text can be written back exactly. Nested braces are followed by depth, so that the outer rule is taken whole.

## Parameters or fields

- `text`: the stylesheet text.

## Returns

The gaps between rules (one more than the rules) and the rules, each with its selector, body and raw text.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
