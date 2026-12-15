# `word`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/steam/vdf.rs:97`
- **Visibility:** private

## Purpose

An unquoted token that starts with `first`: it runs until whitespace or a brace.

## Signature

```rust
fn word(chars: &mut Peekable<Chars>, first: char) -> String
```
