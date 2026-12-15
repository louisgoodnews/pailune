# `build`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/build.rs:13`
- **Visibility:** `pub`

## Purpose

Builds a pack group from encoded files. It sorts the files by folder and name as the game does, removes duplicate paths, packs the stored bytes into one `.paz` with 16-byte aligned entries, and writes the `0.pamt` index with its folder and name tries and its checksum.

## Parameters or fields

- `files`: the encoded files to place. Duplicates by path are dropped after sorting.

## Returns

A `Group` with the `.paz` bytes, the `0.pamt` bytes, and the index checksum for `0.papgt`. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
