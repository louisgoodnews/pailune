# `choice`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/confirm.rs:140`
- **Visibility:** private

## Purpose

The action chosen in the dialog: confirm, cancel, or nothing yet.

## Signature

```rust
fn choice(yes: bool, no: bool, action: &Action) -> Option<Action>
```
