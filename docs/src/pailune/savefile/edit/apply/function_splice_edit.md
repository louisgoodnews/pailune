# `splice_edit`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/savefile/edit/apply.rs:11`
- **Visibility:** private

## Purpose

Applies one edit of a variable length to the body, then fixes the lengths and offsets that depend on it: enclosing object trailers, the TOC entries and the stream size.

## Signature

```rust
fn splice_edit(body: &mut Vec<u8>, e: &SaveEdit) -> Result<()>
```
