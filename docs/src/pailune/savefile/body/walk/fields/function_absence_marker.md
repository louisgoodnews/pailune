# `absence_marker`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/savefile/body/walk/fields.rs:15`
- **Visibility:** private

## Purpose

Checks the absence marker of an absent field: kinds 3, 6 and 7 carry a marker byte of 1.

## Signature

```rust
fn absence_marker(kind: u16, c: &mut Cursor) -> Result<()>
```
