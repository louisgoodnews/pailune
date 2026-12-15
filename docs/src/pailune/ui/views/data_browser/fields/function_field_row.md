# `field_row`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/fields.rs:49`
- **Visibility:** private

## Purpose

Fills one table row with a field's name, type, value and edit button.

## Signature

```rust
fn field_row(mut row: TableRow<'_, '_>, field: &DecodedField, actions: &mut Vec<Action>)
```
