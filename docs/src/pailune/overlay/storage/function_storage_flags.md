# `storage_flags`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/storage.rs:8`
- **Visibility:** `pub`

## Purpose

Returns the storage flags for a packed file, given the flags of the vanilla file it replaces. Partial compression (type 1) is kept only for DDS textures; for any other file it is dropped and the file is stored plain. Table index headers (`.staticinfoheader`, `.pabgh`, `.paseqc`) are always stored without compression. The encryption bits are always kept.

## Parameters or fields

- `vpath`: the virtual path of the file.
- `inherited`: the flags of the vanilla entry, or a default.

## Returns

The flags to store the file with.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
