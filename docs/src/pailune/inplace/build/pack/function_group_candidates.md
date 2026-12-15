# `group_candidates`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/inplace/build/pack.rs:15`
- **Visibility:** `pub(super)`

## Purpose

Sorts the candidate files into their vanilla groups; files that cannot be redirected are recorded in `skipped`.

## Signature

```rust
pub(super) fn group_candidates(vanilla: &Vanilla, files: &BTreeMap<String, PathBuf>, skipped: &mut Vec<String>) -> BTreeMap<String, Vec<(String, PathBuf, u16)>>
```
