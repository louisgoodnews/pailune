# `encode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/encode.rs:7`
- **Visibility:** `pub`

## Purpose

Turns the original bytes of an archive entry into the stored bytes, following its flags: first compress (none or LZ4), then encrypt (none or ChaCha20). This is the reverse of `decode` in `extract`.

## Parameters or fields

- `vpath`: archive path, used for error messages and the cipher seed.
- `data`: the original file content.
- `flags`: the entry's flag word; bits 0–3 select compression and bits 4–7 encryption.

## Returns

The stored bytes.

## Errors

`PailuneError::Archive` for DDS partial compression (not yet supported for writing) or for an unknown compression or encryption value.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
