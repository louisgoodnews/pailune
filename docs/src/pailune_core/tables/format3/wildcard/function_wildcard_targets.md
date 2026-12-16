# `wildcard_targets`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/wildcard.rs:9`
- **Visibility:** `pub(super)`

## Purpose

The byte spans a `[*]` wildcard selects: every element of a list field, or the named subfield of each struct element.

## Signature

```rust
pub(super) fn wildcard_targets<'a>(field: &'a Field, span: (usize, usize), payload: &[u8], segments: &[Segment], label: &str) -> std::result::Result<Vec<TargetSpan<'a>>, String>
```
