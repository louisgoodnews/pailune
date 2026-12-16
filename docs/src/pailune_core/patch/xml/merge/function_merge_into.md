# `merge_into`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/merge.rs:28`
- **Visibility:** private

## Purpose

Works out the edits that merge the elements of a merge file into the candidates of the base. A match marked for deletion is removed. A self-closing match that gains children is rewritten whole by `open_up`. Other matches receive the attributes, except the delete marker, and merge their children recursively. Unmatched elements are appended at `append_at`. A deletion with no match is recorded as missed.

## Parameters or fields

- `base`: the base text.
- `patch`: the merge text.
- `candidates`: the base elements to search.
- `wanted`: the merge elements.
- `append_at`: the position where unmatched elements are added.
- `edits`: the edits found so far, extended in place.
- `out`: the outcome, updated in place.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
