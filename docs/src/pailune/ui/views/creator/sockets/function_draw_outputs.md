# `draw_outputs`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/sockets.rs:37`
- **Visibility:** `pub(super)`

## Purpose

Draws the output sockets on the right edge of a node and records where each one is.  A click on an output socket starts a new wire from it.

## Signature

```rust
pub(super) fn draw_outputs(ui: &mut egui::Ui, painter: &egui::Painter, node: &Node, node_rect: Rect, pointer_pos: Pos2, frame: &mut FrameState)
```
