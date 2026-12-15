# `LoadedTarget`

- **Kind:** type
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/apply.rs:96`
- **Visibility:** private

## Purpose

Reads the file a patch changes and its index header. The body comes from the patched files, the The target's path, its patched bytes, and the untouched bytes when a mod changed it.

## Signature

```rust
type LoadedTarget = (String, Vec<u8>, Option<Vec<u8>>);
```
