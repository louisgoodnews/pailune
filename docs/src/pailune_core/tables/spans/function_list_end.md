# `list_end`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:30`
- **Visibility:** private

## Purpose

End of a list of `elem` values whose count is the u32 at `at`.

## Signature

```rust
fn list_end(elem: &str, data: &[u8], at: usize) -> Option<usize>
```
