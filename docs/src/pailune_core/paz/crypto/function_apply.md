# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/crypto.rs:44`
- **Visibility:** `pub`

## Purpose

Encrypts or decrypts an archive entry in place with ChaCha20. The operation is symmetric, so the same call undoes it.

## Parameters or fields

- `vpath`: archive path of the entry. Its seed comes from the lowercase basename.
- `buf`: the bytes to transform; they are changed in place.

## Returns

`Ok(())` after `buf` has been transformed.

## Errors

`PailuneError::Archive` when the block counter (the seed plus the block count) would pass `u32::MAX`; `buf` is left unchanged in that case.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
