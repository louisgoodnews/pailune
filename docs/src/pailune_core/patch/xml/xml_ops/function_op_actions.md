# `op_actions`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/xml_ops.rs:10`
- **Visibility:** private

## Purpose

The edits that one `<xml-patch>` operation element stands for. `attr_name` and `content` are the operation's attribute name and text; `reserved` lists the attributes that are not `<set>` targets.

## Signature

```rust
fn op_actions(
```
