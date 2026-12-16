# `rule_text`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/ops.rs:44`
- **Visibility:** private

## Purpose

The text of a rule once a mode is applied to the existing rule: a replacement keeps only the new text, any other mode merges the two.

## Signature

```rust
fn rule_text(mode: Mode, existing: &Rule, rule: &Rule) -> String
```
