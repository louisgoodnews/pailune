# `verify_redirects`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/inplace/build/pack.rs:67`
- **Visibility:** `pub(super)`

## Purpose

Checks that the rewritten index parses and holds every redirected record.

## Signature

```rust
pub(super) fn verify_redirects(new_pamt: &[u8], redirects: &BTreeMap<String, Entry>, archive_index: u32) -> Result<()>
```
