# `render`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/edit_panel.rs:31`
- **Visibility:** `pub(super)`

## Purpose

Renders the edit card for the active field edit, with its inputs and buttons.

## Signature

```rust
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, edit: &ActiveFieldEdit, rec: &InspectedRecord, target: &str, actions: &mut Vec<Action>)
```
