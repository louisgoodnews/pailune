# `attr_test`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/patch/html/select.rs:26`
- **Visibility:** private

## Purpose

The name and optional value of an attribute test such as `[name]` or `[name="value"]`, given the text between the brackets.

## Signature

```rust
fn attr_test(inner: &str) -> (String, Option<String>)
```
