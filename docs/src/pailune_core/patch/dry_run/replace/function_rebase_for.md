# `rebase_for`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/replace.rs:75`
- **Visibility:** private

## Purpose

Finds where the original bytes moved to within the anchored record, if they moved.

## Signature

```rust
fn rebase_for(anchor: &Anchor, frame: &Frame, data: &[u8], orig: &[u8]) -> Option<RebaseSuggestion>
```
