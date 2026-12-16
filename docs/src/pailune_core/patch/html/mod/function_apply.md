# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/mod.rs:29`
- **Visibility:** `pub`

## Purpose

Applies an HTML patch to a document. The operations from `<html-patch>` elements come first, then the comment directives. Each operation selects its target elements in the current text, and its edits are spliced in. An operation that matches nothing is recorded in `missed`.

## Parameters or fields

- `base`: the HTML text.
- `patch`: the patch text.

## Returns

The `Outcome`: the patched text, how many operations applied, and the selectors that matched nothing. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
