# `ArchiveStatus`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/status.rs:9`
- **Visibility:** `pub`

## Purpose

What the game's archive metadata says about an installation, in a form the UI can show without changing anything.

## Parameters or fields

- `version`: the game version as text, or `None` when `0.paver` is missing or invalid.
- `registered`: the number of pack groups in `meta/0.papgt`.
- `unregistered`: sorted names of archive folders that hold a `0.pamt` but are not registered, such as leftovers of other mod managers after a game update.
- `error`: the problem found reading the metadata, if any.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
