# `param_schema`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/mcp/tools/list.rs:8`
- **Visibility:** private

## Purpose

Builds the JSON schema of one tool parameter. Arrays hold strings; other kinds are used as given.

## Signature

```rust
fn param_schema(kind: &str, description: &str) -> Value
```
