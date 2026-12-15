# `table_row`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/table_row.rs:10`
- **Visibility:** `pub(super)`

## Purpose

Renders one table row and queues a select action when it is clicked.

## Signature

```rust
pub(super) fn table_row(ui: &mut egui::Ui, table: &TableSummary, is_selected: bool, actions: &mut Vec<Action>)
```
