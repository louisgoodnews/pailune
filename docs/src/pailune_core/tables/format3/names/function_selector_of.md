# `selector_of`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/names.rs:31`
- **Visibility:** private

## Purpose

The selector in the brackets of a segment: `*` is a wildcard, a number an index, anything else none.

## Signature

```rust
fn selector_of(idx_str: &str) -> Selector
```
