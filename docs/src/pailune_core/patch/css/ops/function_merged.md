# `merged`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/ops.rs:43`
- **Visibility:** private

## Purpose

Merges a patch rule into an existing rule: declarations that exist in the base are overridden in place, and new ones are appended.

## Parameters or fields

- `base`: the existing rule.
- `patch`: the rule from the patch.

## Returns

The merged rule text, with the base selector.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
