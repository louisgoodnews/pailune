# `add_pack`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/collect.rs:43`
- **Visibility:** private

## Purpose

Adds a packed file to the overlay input, as an in-place candidate or a pack entry. A file that replaces an earlier one counts as a conflict.

## Signature

```rust
fn add_pack(input: &mut OverlayInput, rel: &Path, source: PathBuf)
```
