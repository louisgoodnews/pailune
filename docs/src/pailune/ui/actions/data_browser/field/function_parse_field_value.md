# `parse_field_value`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/field.rs:42`
- **Visibility:** private

## Purpose

Reads a typed value as the JSON type it looks like: a number, a boolean, JSON, or text.

## Signature

```rust
fn parse_field_value(new_value: &str) -> Value
```
