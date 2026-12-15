# `pack_entries`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/inplace/build/pack.rs:41`
- **Visibility:** `pub(super)`

## Purpose

Encodes one group's entries into a padded archive, and the redirect record of each.

## Signature

```rust
pub(super) fn pack_entries(mut entries: Vec<(String, PathBuf, u16)>) -> Result<(Vec<u8>, BTreeMap<String, Entry>)>
```
