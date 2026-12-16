# `predicate_holds`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/matches.rs:73`
- **Visibility:** private

## Purpose

Whether one record satisfies one predicate: `key` and `name` (or `entry`) test the record itself, a mapped field is decoded and compared, and an unmapped field of a partial table is searched for in the payload.

## Signature

```rust
fn predicate_holds(
```
