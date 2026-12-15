# `extract`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/extract.rs:55`
- **Visibility:** `pub`

## Purpose

Reads one archived file from its group folder and returns its original content. It reads the stored bytes, decodes them, and checks the result against the original size in the index.

## Parameters or fields

- `group_dir`: the group folder that holds the `.paz` files.
- `vpath`: archive path of the file.
- `record`: the index record for the file.

## Returns

The original file content, exactly `record.orig_size` long.

## Errors

The errors of `read_stored` and `decode`, and `PailuneError::Archive` when the decoded length differs from `record.orig_size`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
