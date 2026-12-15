# `apply`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/navigation.rs:10`
- **Visibility:** `pub(super)`

## Purpose

Applies this frame's zoom and pan input to the canvas view.  Scrolling over the canvas zooms, clamped to 0.5..=2.0. A primary-button drag pans only when no node is being dragged, and a middle-button drag always pans.

## Signature

```rust
pub(super) fn apply(ui: &egui::Ui, response: &egui::Response, app: &mut PailuneApp)
```
