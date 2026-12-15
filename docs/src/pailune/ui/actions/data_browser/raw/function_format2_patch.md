# `format2_patch`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/raw.rs:59`
- **Visibility:** private

## Purpose

Adds a patch change for a raw change to a format-2 mod.

## Signature

```rust
fn format2_patch(doc: &mut Value, game_file: &str, record_name: &str, rel_offset: usize, original_hex: &str, clean_hex: String) -> Result<()>
```
