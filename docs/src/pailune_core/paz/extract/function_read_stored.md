# `read_stored`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/extract.rs:11`
- **Visibility:** `pub`

## Purpose

Reads the stored bytes of one entry from its archive file, `<paz_index>.paz` inside the group folder.

## Parameters or fields

- `group_dir`: the group folder that holds the `.paz` files.
- `record`: the index record that gives the archive number, offset and stored size.

## Returns

The stored bytes, exactly `record.stored_size` long.

## Errors

An I/O error, tagged with the archive path, when the file cannot be opened, seeked or read in full.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
