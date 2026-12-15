# `collect`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/collect.rs:11`
- **Visibility:** `pub`

## Purpose

Walks every enabled mod in load order and sorts its deployable files into the overlay's inputs: files to pack (in-place candidates go to their own map), JSON and text patches, and prebuilt group folders. A later mod replaces an earlier one for the same path, and each replacement is counted as a conflict.

## Parameters or fields

- `staging`: the folder that holds each mod's staged files.
- `registry`: the mod registry, with the load order.

## Returns

The collected `OverlayInput`.

## Errors

Errors from listing a mod's deployable files.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
