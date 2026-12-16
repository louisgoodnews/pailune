# `walk`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:78`
- **Visibility:** private

## Purpose

Collects the elements that match a descendant chain of compound selectors. The last compound must match the element itself, and the earlier ones must match an ancestor, in that order. The search descends through all of the elements.

## Parameters or fields

- `elements`: the elements to search.
- `chain`: the compound selectors, outermost first.
- `out`: the list the matches are added to, in document order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
