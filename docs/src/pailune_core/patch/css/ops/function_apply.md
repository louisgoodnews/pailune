# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/ops.rs:58`
- **Visibility:** `pub`

## Purpose

Applies a CSS patch to a stylesheet. Merge is the default mode. Rules are replaced, merged, removed or appended as the patch's operations say, and the line endings of the base are kept.

## Parameters or fields

- `base`: the stylesheet text.
- `patch`: the patch text.

## Returns

The patched stylesheet. Cannot fail; operations that cannot match are appended as new rules.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
