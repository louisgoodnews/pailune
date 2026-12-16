# `attr_test`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:26`
- **Visibility:** private

## Purpose

The name and optional value of an attribute test such as `[name]` or `[name="value"]`, given the text between the brackets.

## Signature

```rust
fn attr_test(inner: &str) -> (String, Option<String>)
```
