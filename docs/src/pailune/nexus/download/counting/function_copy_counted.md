# `copy_counted`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/nexus/download/counting.rs:18`
- **Visibility:** `pub(super)`

## Purpose

Copies a download from the network reader into its `.part` file, and reports progress as bytes pass through. It replaces the former `Counting` reader wrapper, whose `&mut self` `read` method held the running totals. The totals are now local variables of one loop, so no stateful method remains.

## Parameters

- `reader`: the response body, read until it reports end of input.
- `writer`: the destination file, written in full for every chunk read.
- `start`: bytes already on disk before this call, so the reported totals include a resumed download.
- `total`: the full size in bytes, when the server reports it.
- `progress`: called as `(bytes done, total)` after each chunk, at most once per 256 KiB, and once more at end of input.

## Returns

`Ok` with the number of bytes copied by this call (not counting `start`). An I/O error from either side is returned as is. Interrupted reads are retried.

## Errors

Returns the `std::io::Error` of the failed read or write. The caller maps it into a `PailuneError` with the `.at(path)` context.

## Example

```rust
// Illustrative only: the function is crate-private.
let copied = copy_counted(&mut body, &mut file, have, total, &|_, _| {})?;
```

## Notes

Used by `fetch::attempt`. Resumed downloads pass the size already on disk as `start`, so progress stays monotonic across retries. The 256 KiB throttle keeps UI updates cheap, as the former wrapper did.
