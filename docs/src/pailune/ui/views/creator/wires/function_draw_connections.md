# `draw_connections`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/wires.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Draws a committed wire for every connection whose two sockets are on screen.

## Signature

```rust
pub(super) fn draw_connections(painter: &egui::Painter, app: &PailuneApp, outputs: &SocketMap, inputs: &SocketMap)
```
