# `detect_name_format`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/detect.rs:12`
- **Visibility:** pub(crate)

## Purpose

Chooses the encoding of a file-name trie block.

## Parameters or fields

- `block`: the raw name block of a `0.pamt`.

## Returns

`TrieFormat::Varint` when the block is a non-empty, exact current-layout trie; `TrieFormat::Legacy` otherwise, including for an empty block.

## Errors

Cannot fail. A legacy trie never passes the exact check: its first node is a root whose parent is `0xFFFFFFFF`, which the current layout cannot decode.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Current-layout detection is deliberately strict so that a legacy block is never misread.
