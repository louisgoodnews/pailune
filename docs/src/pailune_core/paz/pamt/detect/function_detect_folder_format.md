# `detect_folder_format`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/detect.rs:22`
- **Visibility:** pub(crate)

## Purpose

Chooses the encoding of the folder-name block, checking each folder hash.

## Parameters or fields

- `block`: the raw directory block of a `0.pamt`.
- `folders`: each folder record's `(hash, name offset)`.

## Returns

`TrieFormat::Varint` only when the block passes the exact check and every folder resolves to a path whose `pa_hash` equals the record's hash; `TrieFormat::Legacy` otherwise.

## Errors

Cannot fail. A mismatch falls back to the legacy reader, as the parser did before the current layout was added.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

The hash check is what separates the two layouts for directory blocks, where the exact check alone is not enough.
