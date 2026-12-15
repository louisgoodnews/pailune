# `next_token`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/steam/vdf.rs:77`
- **Visibility:** private

## Purpose

The next token, skipping whitespace and `//` comments; `None` at the end of the text.

## Signature

```rust
fn next_token(chars: &mut Peekable<Chars>) -> Option<Token>
```
