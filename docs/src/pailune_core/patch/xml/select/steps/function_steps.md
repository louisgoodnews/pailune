# `steps`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/steps.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Splits a selection path into its steps. A path that does not start with `/` searches descendants for its first step, and a `//` separator makes the following step a descendant step.

## Parameters or fields

- `path`: the selection path, such as `/a/b` or `//a[@k='v']`.

## Returns

The steps in order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
