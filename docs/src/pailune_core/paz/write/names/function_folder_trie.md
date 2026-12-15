# `folder_trie`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/names.rs:20`
- **Visibility:** `pub(super)`

## Purpose

Encodes the folder names of a group as a trie with one node per path segment. Each node stores its parent's offset, and the segment it adds. Shared prefixes are written once.

## Parameters or fields

- `folders`: the folder paths, in sorted order.

## Returns

The encoded trie bytes, and a map from each folder path to the byte offset of its node.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
