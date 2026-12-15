# `field_value`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/savefile/body/walk/fields.rs:15`
- **Visibility:** private

## Purpose

The value of one present field of the given kind and size, read at the cursor.

## Signature

```rust
fn field_value(body: &Body, c: &mut Cursor, kind: u16, size: usize, depth: usize) -> Result<Value>
```
