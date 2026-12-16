# `wanted_target`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/index.rs:20`
- **Visibility:** private

## Purpose

The target of element `idx` when it is the wanted one. A struct element is always resolved; a scalar is a target only when the selector ends there. `None` when the element is not wanted, or is not a target.

## Signature

```rust
fn wanted_target<'a>(
```
