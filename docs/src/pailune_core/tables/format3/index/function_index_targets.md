# `index_targets`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/index.rs:9`
- **Visibility:** `pub(super)`

## Purpose

The byte spans an index selector such as `[2]` selects: the element at that index of a list field, or the named subfield of that struct element.

## Signature

```rust
pub(super) fn index_targets<'a>(field: &'a Field, span: (usize, usize), payload: &[u8], segments: &[Segment], label: &str, wanted_idx: &usize) -> std::result::Result<Vec<TargetSpan<'a>>, String>
```
