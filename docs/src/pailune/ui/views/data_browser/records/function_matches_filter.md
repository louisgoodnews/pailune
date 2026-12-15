# `matches_filter`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/records.rs:72`
- **Visibility:** private

## Purpose

Returns true when the record's name or key contains the lower-case filter, or when there is no filter.

## Signature

```rust
fn matches_filter(record: &Record, filter: &str) -> bool
```
