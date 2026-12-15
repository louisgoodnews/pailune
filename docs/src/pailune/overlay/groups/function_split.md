# `split`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/groups.rs:28`
- **Visibility:** `pub`

## Purpose

Splits packed files into archive groups: the files that are not table files form the main group, which comes first if it has files, and each data table gets a group of its own, in path order.

## Parameters or fields

- `packed`: the packed files.

## Returns

One list of files per group.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
