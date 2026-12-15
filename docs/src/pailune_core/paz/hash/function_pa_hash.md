# `pa_hash`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/hash.rs:58`
- **Visibility:** `pub`

## Purpose

Computes the Pailune archive hash of `data`: Bob Jenkins' lookup3 `hashlittle` with the seed `SEED`. The same hash covers the index checksums, folder and texture path hashes, and the ChaCha20 seed.

## Parameters or fields

- `data`: the bytes to hash.

## Returns

The 32-bit hash. Empty input returns the initial state without mixing. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
