# `folder_file_problems`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_check.rs:27`
- **Visibility:** private

## Purpose

The problems with the files of one folder: their order by name, their alignment, and whether each fits in its archive. `files` holds the folder's records as (name, offset, stored size, archive).

## Signature

```rust
fn folder_file_problems<'a>(
```
