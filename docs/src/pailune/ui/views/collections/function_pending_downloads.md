# `pending_downloads`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/collections.rs:31`
- **Visibility:** private

## Purpose

The collapsible list of members still waiting for a download.

## Signature

```rust
fn pending_downloads(ui: &mut egui::Ui, slug: &str, pending: &[&Member]) -> Vec<Action>
```
