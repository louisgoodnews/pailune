# `raw_change`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/raw.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Records a raw byte change in the mod's document, in the format the document already uses.

## Signature

```rust
pub(super) fn raw_change(doc: &mut Value, game_file: &str, record_key: u64, record_name: &str, rel_offset: usize, original_hex: &str, new_value: &str) -> Result<()>
```
