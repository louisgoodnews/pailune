# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/filter.rs:43`
- **Visibility:** `pub(super)`

## Purpose

Applies one step to each context element, where `None` stands for the document. With a descendant step, matches are also collected from the children of every element below each context element.

## Parameters or fields

- `roots`: the top-level elements.
- `context`: the context elements; `None` is the document.
- `step`: the step.

## Returns

The matching elements.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
