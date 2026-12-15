# `record_list`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/records.rs:46`
- **Visibility:** private

## Purpose

Renders the scrollable list of records that match the search, up to `RECORD_LIMIT` rows.

## Signature

```rust
fn record_list(ui: &mut egui::Ui, app: &PailuneApp, actions: &mut Vec<Action>)
```
