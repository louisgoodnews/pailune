# `group_count`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:42`
- **Visibility:** private

## Purpose

Finds N, the group count the current layout does not store.

## Parameters or fields

- `data`: the file.

## Returns

N, when exactly one count in `0..=255` fits the file. Zero or several fitting counts give `None`.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Rule: the file length fixes the table size for each N, and only the true N also puts every name offset on a valid name.
