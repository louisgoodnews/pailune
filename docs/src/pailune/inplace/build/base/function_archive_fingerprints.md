# `archive_fingerprints`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/inplace/build/base.rs:92`
- **Visibility:** private

## Purpose

Fingerprints every `.paz` archive in the group folders of the game. Folders that cannot be read are skipped; a file whose hash cannot be read gets an empty hash.

## Signature

```rust
fn archive_fingerprints(game_dir: &Path, vanilla: &Vanilla) -> Vec<Fingerprint>
```
