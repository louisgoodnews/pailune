# `REPORT_EVERY`

- **Kind:** const
- **Crate:** `pailune`
- **Source:** `src/nexus/download/counting.rs:7`
- **Visibility:** private

## Purpose

The number of bytes between two progress reports of `copy_counted`, so that a fast download does not flood the UI. The value is 256 KiB.

## Notes

Progress is also reported once at end of input, whatever the byte count. See `function_copy_counted.md`.
