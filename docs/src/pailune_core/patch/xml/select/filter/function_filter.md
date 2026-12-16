# `filter`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/filter.rs:28`
- **Visibility:** private

## Purpose

Applies a step's predicates to the children of one parent that match its name test. A numeric predicate selects the element at that position among the matching siblings, counting from 1 as in XPath.

## Parameters or fields

- `children`: the children of the parent.
- `step`: the step.

## Returns

The elements that pass every predicate, in order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
