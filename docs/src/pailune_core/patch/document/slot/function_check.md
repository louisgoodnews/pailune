# `check`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/slot.rs:19`
- **Visibility:** `pub`

## Purpose

Parses a JSON mod document exactly as Apply does, so that a document that passes here also loads there.

## Parameters or fields

- `text`: the document text.

## Returns

The parsed mod.

## Errors

The parse error as text, with the line and column for JSON syntax errors.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
