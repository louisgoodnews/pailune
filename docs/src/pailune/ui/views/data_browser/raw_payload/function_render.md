# `render`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/raw_payload.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Renders the collapsible raw payload of a record, open by default when it has no verified fields.

## Signature

```rust
pub(super) fn render(ui: &mut egui::Ui, rec: &InspectedRecord, actions: &mut Vec<Action>)
```
