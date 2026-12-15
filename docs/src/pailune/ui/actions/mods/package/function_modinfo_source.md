# `modinfo_source`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/mods/package.rs:62`
- **Visibility:** private

## Purpose

The metadata JSON of a mod: `modinfo.json`, or else the first JSON file of the folder that has a `modinfo` object.

## Signature

```rust
fn modinfo_source(mod_dir: &Path) -> Option<serde_json::Value>
```
