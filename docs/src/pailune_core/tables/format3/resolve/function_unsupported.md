# `unsupported`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/resolve.rs:12`
- **Visibility:** private

## Purpose

Reports whether an intent uses a feature that Pailune does not carry out yet. Currently no intent is refused here, so this always returns `None`. It is the hook where newer format revisions would be rejected.

## Parameters or fields

- `_i`: the intent to check.

## Returns

The reason the intent cannot be applied, or `None` when it can.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
