# `progress_text`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/jobs.rs:30`
- **Visibility:** private

## Purpose

The progress as text: "done / total" in bytes, or in MiB when large, or just done.

## Signature

```rust
fn progress_text(done: u64, total: Option<u64>) -> String
```
