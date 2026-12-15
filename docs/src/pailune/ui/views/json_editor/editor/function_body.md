# `body`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/editor.rs:86`
- **Visibility:** private

## Purpose

Renders the change table, a hint about the error, or the raw JSON editor.

## Signature

```rust
fn body(ui: &mut egui::Ui, id: egui::Id, draft: &mut Draft, checked: &Result<JsonMod, String>)
```
