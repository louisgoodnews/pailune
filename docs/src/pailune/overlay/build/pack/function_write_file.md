# `write_file`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/pack.rs:73`
- **Visibility:** `pub(super)`

## Purpose

Writes bytes to a file, creating its parent folder first.

## Parameters or fields

- `path`: the file to write.
- `bytes`: the content.

## Returns

`Ok(())` once written.

## Errors

An I/O error, tagged with the failing path.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
