# `Encryption`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/mod.rs:41`
- **Visibility:** `pub`

## Purpose

How an archive entry is encrypted, taken from bits 4–7 of its flags.

## Parameters or fields

- `None`: stored in the clear.
- `ChaCha20`: encrypted with the cipher in `crypto`.
- `Unknown(u8)`: a value the format documentation has never observed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
