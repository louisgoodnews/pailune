# `free_names`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/pack.rs:17`
- **Visibility:** `pub(super)`

## Purpose

Returns `count` four-digit group names that are unused. The names start above the highest numeric name already taken, and no name that is taken or that exists in the game folder is returned.

## Parameters or fields

- `game_dir`: the game folder.
- `taken`: the group names already in use.
- `count`: how many names to return.

## Returns

The names, in ascending order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
