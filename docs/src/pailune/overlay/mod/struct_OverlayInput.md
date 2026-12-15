# `OverlayInput`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/overlay/mod.rs:25`
- **Visibility:** `pub`

## Purpose

The archive content gathered from the enabled mods, in load order.

## Parameters or fields

- `packs`: virtual path to the staged file. Later mods win.
- `inplace`: in-place files, by virtual path, to the staged file.
- `prebuilt`: prebuilt group folders, in load order.
- `patches`: byte-patch JSON files as `(mod name, file)`, in load order.
- `text_patches`: CSS, XML and HTML patches as `(mod name, target, file)`, in load order.
- `conflicts`: the number of virtual paths that more than one mod provides.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
