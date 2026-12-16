# `Slot`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/slot.rs:7`
- **Visibility:** `pub`

## Purpose

Which value of a JSON mod document an edit replaces: the new bytes of a format-2 change, or the `new` value of a format-3 intent.

## Parameters or fields

- `Patched { patch, change }`: the new bytes of change `change` in patch `patch`.
- `Intent { target, intent }`: the `new` value of intent `intent` in target `target`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
