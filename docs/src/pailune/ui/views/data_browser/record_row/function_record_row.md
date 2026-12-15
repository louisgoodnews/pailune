# `record_row`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/record_row.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Renders one record row and queues a select action when it is clicked.  Records with no name are shown as `Record #<key>`.

## Signature

```rust
pub(super) fn record_row(ui: &mut egui::Ui, record: &Record, is_selected: bool, actions: &mut Vec<Action>)
```
