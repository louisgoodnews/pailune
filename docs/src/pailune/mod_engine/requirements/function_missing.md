# `missing`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/mod_engine/requirements.rs:46`
- **Visibility:** `pub`

## Purpose

Finds the requirements that no mod in the list provides, so the mod list can warn about them.

## Signature

```rust
pub fn missing(requirements: &[String], registry: &Registry) -> Vec<String>
```

## Parameters or fields

- `requirements`: names from [`declared`](function_declared.md).
- `registry`: the installed mods in load order.

## Returns

The requirements in their original order that match no mod name. Names match ignoring case. A disabled mod still counts as provided.

## Errors

Cannot fail.

## Notes

Only a warning source. Nothing in deploy or apply reads the result.
