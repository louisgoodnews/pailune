# `render`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/edit_actions.rs:13`
- **Visibility:** `pub(super)`

## Purpose

Renders the add, cancel and open-in-editor buttons, and queues the actions they trigger.  The add button is disabled while there is no target mod or no new value.

## Signature

```rust
pub(super) fn render(ui: &mut egui::Ui, app: &PailuneApp, edit: &ActiveFieldEdit, rec: &InspectedRecord, target: &str, draft: &EditDraft, actions: &mut Vec<Action>)
```
