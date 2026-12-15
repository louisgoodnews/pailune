# `set_field_intent`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/field.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Sets a field of a record through a format-3 intent, replacing an earlier intent for the same record.

## Signature

```rust
pub(super) fn set_field_intent(doc: &mut Value, game_file: &str, record_key: u64, record_name: &str, field: &str, new_value: &str) -> Result<()>
```
