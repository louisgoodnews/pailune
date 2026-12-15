# `prebuilt_crc`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/pack.rs:81`
- **Visibility:** `pub(super)`

## Purpose

Returns the checksum of a prebuilt group's index. The index is parsed first, so an invalid index is rejected.

## Parameters or fields

- `group`: the group folder, which holds a `0.pamt`.

## Returns

The index checksum.

## Errors

`PailuneError::Invalid` when the index cannot be read or parsed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
