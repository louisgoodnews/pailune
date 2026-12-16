# `Mode`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/types.rs:13`
- **Visibility:** `pub(super)`

## Purpose

How a patch rule is combined with an existing rule with the same selector. The mode is set by the latest directive.

## Parameters or fields

- `Merge`: declarations are overridden or appended in place.
- `Replace`: the rule is replaced by the patch's text.
- `Add`: the rule is appended, even when a rule with that selector exists.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
