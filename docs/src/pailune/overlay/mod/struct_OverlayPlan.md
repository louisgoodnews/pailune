# `OverlayPlan`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/overlay/mod.rs:42`
- **Visibility:** `pub`

## Purpose

What the overlay contributes to a deployment.

## Parameters or fields

- `links`: symlinks for the group folders and the generated `0.papgt`.
- `packed`: the number of files packed into Pailune's group.
- `replaced`: how many of those replace a game file.
- `groups`: the registered group names, highest priority first.
- `skipped`: the files left out, each with its reason.
- `patch_notes`: the results of the patches, per mod.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
