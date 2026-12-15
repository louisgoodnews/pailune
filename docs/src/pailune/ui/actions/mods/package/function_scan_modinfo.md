# `scan_modinfo`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/mods/package.rs:70`
- **Visibility:** private

## Purpose

The `modinfo` object of the first JSON file in `mod_dir` that has one.

## Signature

```rust
fn scan_modinfo(mod_dir: &Path) -> Option<serde_json::Value>
```
