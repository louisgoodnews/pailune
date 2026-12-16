# `describe`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/frame.rs:14`
- **Visibility:** `pub(super)`

## Purpose

Names a change for reports: its label if it has one, otherwise its absolute offset in hex, otherwise the word `change`.

## Parameters or fields

- `change`: the change.
- `at`: its resolved offset, if it has one.

## Returns

The description. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
