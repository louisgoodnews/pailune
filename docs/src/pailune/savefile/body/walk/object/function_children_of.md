# `children_of`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/savefile/body/walk/object.rs:41`
- **Visibility:** private

## Purpose

The embedded objects that a field value holds directly: the object itself, or each item of a list.

## Signature

```rust
fn children_of(value: &Value) -> Vec<&Object>
```
