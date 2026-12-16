# `apply`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/text.rs:23`
- **Visibility:** `pub`

## Purpose

Applies a text patch to the current text of its target. The engine is chosen by the target's extension: `.xml` uses the XML engine, `.html` the HTML engine, and anything else the CSS engine.

## Parameters or fields

- `target`: the virtual path of the file being patched.
- `file_name`: the patch file name, used in XML error messages.
- `base`: the current text of the target.
- `patch`: the patch text.

## Returns

The `TextResult`.

## Errors

`PailuneError::Invalid` when the XML engine rejects the patch. The CSS and HTML engines do not fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
