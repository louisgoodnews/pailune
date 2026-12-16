# `open_up`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/merge.rs:85`
- **Visibility:** private

## Purpose

Rewrites a self-closing element as an element with content. The result has the merged attributes and the children of the merge element. The whole element is replaced by one edit, so that attribute changes and new content cannot collide.

## Parameters or fields

- `base`: the base text.
- `patch`: the merge text.
- `found`: the self-closing element in the base.
- `w`: the merge element.

## Returns

The edit that replaces `found`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
