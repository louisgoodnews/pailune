# `struct_target`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/index.rs:19`
- **Visibility:** private

## Purpose

The target of index `idx` of a struct list element at `elem`: the element itself when the selector ends there, else the named subfield of the element.

## Signature

```rust
fn struct_target<'a>(
```
