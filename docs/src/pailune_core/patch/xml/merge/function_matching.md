# `matching`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/merge.rs:15`
- **Visibility:** private

## Purpose

Finds the element of `candidates` that a merge element refers to. When the merge element has an identity attribute, the match has the same tag and the same identity value. An element with no identity but with children matches the first candidate with its tag. Otherwise nothing matches.

## Parameters or fields

- `candidates`: the elements of the base to search.
- `wanted`: the merge element.

## Returns

The matching element, or `None`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
