# `overlaps`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/value_conflicts.rs:46`
- **Visibility:** `pub`

## Purpose

Finds the byte ranges that two mods change in the same game file. Patches are resolved against the vanilla data, format-3 fields included, and their changed spans are compared in load order. Nothing is read when fewer than two mods ship patches.

## Parameters or fields

- `info`: the Steam install information.
- `patches`: the `(mod name, file)` pairs, in load order.

## Returns

One `Overlap` per pair of mods and file that share changed bytes.

## Errors

Errors from loading the vanilla table or the `0.papgt` snapshot.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
