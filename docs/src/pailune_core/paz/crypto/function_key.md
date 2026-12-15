# `key`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/crypto.rs:29`
- **Visibility:** `pub`

## Purpose

Derives the 32-byte ChaCha20 key from a seed.

## Parameters or fields

- `seed`: the 32-bit seed from `seed`.

## Returns

The key as eight little-endian words: `seed ^ KEY_BASE ^ KEY_DELTAS[i]`, word `i`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
