# `read_chunk`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/nexus/download/verify.rs:21`
- **Visibility:** private

## Purpose

Reads the next chunk of an archive into a buffer for `md5_hex`, and retries a read that the operating system interrupted. It replaces the former `Md5Writer`, whose `io::Write` impl held the running hash as `&mut self` state. The hash is now a local in `md5_hex`.

## Parameters

- `file`: the archive, opened for reading.
- `buf`: the chunk buffer, filled from the start.

## Returns

`Ok` with the number of bytes read; `0` means end of file. Other I/O errors are returned unchanged.

## Errors

Returns the `std::io::Error` of the failed read. `md5_hex` maps it with `.at(path)`.

## Example

Illustrative only: the function is private to `verify.rs`.

## Notes

Recursion is bounded in practice because interrupted reads are rare. The match guard keeps the nesting within the two-level limit.
