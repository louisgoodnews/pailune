# `skip_struct`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:40`
- **Visibility:** private

## Purpose

End of the subfields of a struct, which follow each other from `at`.

## Signature

```rust
fn skip_struct(subfields: &[Field], data: &[u8], at: usize) -> Option<usize>
```
