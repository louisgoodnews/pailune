# `register`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/vanilla/register.rs:12`
- **Visibility:** `pub`

## Purpose

Builds a new `0.papgt` table with the overlay groups registered in front of the vanilla groups, as DMM does. The overlays come first in the group list, so their names also come first in the string table.

## Parameters or fields

- `vanilla`: the vanilla table.
- `overlays`: the group name and the `0.pamt` checksum of each overlay, highest priority first.

## Returns

A copy of `vanilla` with the overlay groups added; the other header fields are unchanged. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
