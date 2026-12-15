# `load_target`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/apply.rs:95`
- **Visibility:** private

## Purpose

Reads the file a patch changes and its index header. The body comes from the patched files, the mod's own copy or vanilla, in that order; the first version of the body is kept for later patches.

## Signature

```rust
fn load_target(game_dir: &Path, base: &Vanilla, game_file: &str, files: &BTreeMap<String, Vec<u8>>, packed: &BTreeMap<String, PathBuf>, unmodded: &mut BTreeMap<String, Vec<u8>>) -> Result<(String, Vec<u8>, Option<Vec<u8>>), PailuneError>
```
