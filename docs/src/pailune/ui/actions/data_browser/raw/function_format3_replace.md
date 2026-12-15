# `format3_replace`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/raw.rs:39`
- **Visibility:** private

## Purpose

Adds a replace intent for a raw change to a format-3 mod.

## Signature

```rust
fn format3_replace(doc: &mut Value, game_file: &str, record_key: u64, record_name: &str, original_hex: &str, clean_hex: String) -> Result<()>
```
