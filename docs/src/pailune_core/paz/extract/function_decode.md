# `decode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/extract.rs:22`
- **Visibility:** `pub`

## Purpose

Turns the stored bytes of an entry back into the original content: it decrypts first, then decompresses. For DDS partial storage the file type decides the decoder: `.dds` and `.pac` have their own decoders, and other types are accepted only when the stored size already equals the original size.

## Parameters or fields

- `vpath`: archive path, used for the cipher seed and for error messages.
- `record`: the index record with the flags and original size.
- `stored`: the stored bytes, consumed and changed in place.

## Returns

The original file content.

## Errors

`PailuneError::Archive` for an unknown encryption or compression value, an LZ4 failure, a DDS or `.pac` decode failure, or DDS partial storage of a file type that has no decoder.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
