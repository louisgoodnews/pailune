# `vanilla_papgt`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/source.rs:19`
- **Visibility:** `pub(crate)`

## Purpose

Returns the vanilla `0.papgt`. Once Pailune has deployed, this is the snapshot. Before that, the live file is still untouched, so it is read instead.

## Parameters or fields

- `info`: the Steam install information.

## Returns

The `0.papgt` bytes.

## Errors

An I/O error when neither the snapshot nor the live file can be read.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
