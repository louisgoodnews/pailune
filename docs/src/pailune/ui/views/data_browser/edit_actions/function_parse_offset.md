# `parse_offset`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/edit_actions.rs:80`
- **Visibility:** private

## Purpose

Parses a relative offset typed in the edit card.  Text starting with `0x` or `0X` is read as hex, anything else as decimal. Returns 0 when the text does not parse.

## Signature

```rust
fn parse_offset(text: &str) -> usize
```
