# `fixture`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check/tests.rs:16`
- **Visibility:** private

## Purpose

Builds a temporary game folder with one plain file and one table body, and a staged mod folder holding the given field text.

## Parameters or fields

- `field`: the mod file text to stage.

## Returns

The temp dir guard (kept alive by the caller), the game folder and the mod folder.

## Example

_Only temp dirs are used; no real game folder is touched._
