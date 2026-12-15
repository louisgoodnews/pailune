# `pack`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/pack.rs:32`
- **Visibility:** `pub(super)`

## Purpose

Encodes each file that the overlay packs, using the flags of the game file it replaces. Patched content replaces a mod's file of the same path. Textures are packed into the texture table `textures` as well. A file that cannot be encoded is skipped and its reason recorded.

## Parameters or fields

- `input`: the collected mod files.
- `patched`: the patched content by virtual path.
- `base`: the loaded vanilla table.
- `textures`: the texture table being rebuilt, changed in place.

## Returns

The packed files, and the messages for the files that were skipped.

## Errors

Read errors for mod files that cannot be read. An encoding failure is not an error here: the file is skipped.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
