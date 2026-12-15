# `drag_header`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/card.rs:53`
- **Visibility:** `pub(super)`

## Purpose

Makes the header draggable and moves the node by this frame's drag.  Returns true when the header was dragged this frame.

## Signature

```rust
pub(super) fn drag_header(ui: &mut egui::Ui, header_rect: Rect, node: &mut Node) -> bool
```
