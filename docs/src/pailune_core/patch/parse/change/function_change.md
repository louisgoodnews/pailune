# `change`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/change.rs:26`
- **Visibility:** `pub(super)`

## Purpose

Parses one entry of a patch's `changes` list. The anchor is an entry name with a relative offset when both are given, and a plain offset otherwise. The kind is `insert` or a replace (`replace`, `patch` or `write`), and the bytes are read from the keys the community tools use.

## Parameters or fields

- `raw`: the JSON object of the change.

## Returns

The parsed `Change`.

## Errors

`PailuneError::Invalid` for a change with no offset, an insert with no bytes, a replace with no patched bytes, an unknown kind, or bytes that are not hex.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
