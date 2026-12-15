# `draw_active`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/wires.rs:31`
- **Visibility:** `pub(super)`

## Purpose

Draws the wire being dragged from a selected output socket to the pointer.  Draws nothing when no wire is being dragged or its output socket is off screen.

## Signature

```rust
pub(super) fn draw_active(painter: &egui::Painter, app: &PailuneApp, outputs: &SocketMap, pointer_pos: Pos2)
```
