# `apply_one`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/text.rs:34`
- **Visibility:** private

## Purpose

Applies one patch file to one target. Returns whether every change was found, and the note text. A changed target is stored in the patched files.

## Signature

```rust
fn apply_one(game_dir: &Path, base: &Vanilla, packed: &BTreeMap<String, PathBuf>, files: &mut BTreeMap<String, Vec<u8>>, target: &str, file: &Path) -> (bool, String)
```
