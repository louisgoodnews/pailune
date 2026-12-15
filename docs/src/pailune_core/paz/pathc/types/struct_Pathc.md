# `Pathc`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pathc/types.rs:23`
- **Visibility:** `pub`

## Purpose

The whole texture table `0.pathc`: its template records, the sorted path hashes with their map entries, the collision list, and the path blob. Unknown header words are kept.

## Parameters or fields

- `unknown`: the two header words the format does not yet explain.
- `record_size`: byte length of each template record.
- `records`: the template records.
- `hashes`: sorted path hashes, parallel to `map`.
- `map`: one `MapEntry` per hash.
- `collisions`: entries for hashes shared by several paths.
- `blob`: the path strings that collision entries point to.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
