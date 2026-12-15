# `TrieFormat`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/names.rs:12`
- **Visibility:** pub(crate)

## Purpose

Names the two encodings of a name-trie block.

## Parameters or fields

- `Legacy`: u32 parent offset, u8 length, fragment (games up to 2.3.2).
- `Varint`: LEB128 parent delta, u8 length, UTF-8 fragment (current game builds).

## Returns

Not returned; used to select a decoder in `resolve_name`.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Chosen per block by `detect_name_format` and `detect_folder_format`, never from the build number.
