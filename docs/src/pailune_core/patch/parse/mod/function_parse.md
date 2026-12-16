# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/mod.rs:20`
- **Visibility:** `pub`

## Purpose

Parses a JSON mod file. A file that declares format 3, or has an `intents` or `targets` list, is read as field intents, which are resolved against the table when applied. Any other file is read as byte patches (format 2), with its title, its `allow_partial_apply` flag and its changes.

## Parameters or fields

- `text_in`: the file text; a byte order mark is ignored.

## Returns

The parsed `JsonMod`.

## Errors

A JSON syntax error, or `PailuneError::Invalid` when a byte-patch file has no `patches` list, a patch has no game file, or a value is malformed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
