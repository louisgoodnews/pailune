# `set_actions`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/patch/html/elements.rs:11`
- **Visibility:** private

## Purpose

The actions of a `<set>` element: each attribute sets an attribute, except a `class` value made only of `+` and `-` tokens, which adds or removes classes.

## Signature

```rust
fn set_actions(op: &Element) -> Vec<HtmlAction>
```
