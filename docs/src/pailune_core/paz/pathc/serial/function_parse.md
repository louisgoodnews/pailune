# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pathc/serial.rs:13`
- **Visibility:** `pub`

## Purpose

Parses the texture table `0.pathc`: the header words, the template records, the sorted path hashes, the map entries, the collision list and the path blob.

## Parameters or fields

- `data`: the bytes of `0.pathc`.

## Returns

The parsed `Pathc`. Unknown header words are kept.

## Errors

A reader error when the table is truncated.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
