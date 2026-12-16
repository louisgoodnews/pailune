# `summary`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/text.rs:12`
- **Visibility:** private

## Purpose

Builds the result of an XML or HTML patch: the new text, a log line with the change count and any targets that were not found, and whether all targets were found.

## Parameters or fields

- `out`: the patch outcome.
- `kind`: the format name for the log line, such as `XML`.

## Returns

The `TextResult`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
