# `card_rect`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/nodes.rs:64`
- **Visibility:** private

## Purpose

Returns the screen rectangle of a node card, sized to fit its sockets.  Uses the node's position before any drag applied in this frame.

## Signature

```rust
fn card_rect(origin: Pos2, node: &Node) -> Rect
```
