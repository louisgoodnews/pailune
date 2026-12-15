# `read_all`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/read.rs:13`
- **Visibility:** `pub`

## Purpose

Reads and parses every JSON patch file, keeping load order. A file that cannot be read or parsed is kept as an error, so that it can be reported.

## Parameters or fields

- `files`: the `(mod name, file)` pairs in load order.

## Returns

One `ModPatch` per file. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
