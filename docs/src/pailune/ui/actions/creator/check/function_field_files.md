# `field_files`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check.rs:55`
- **Visibility:** private

## Purpose

Lists the `.field.json` files directly inside a staged mod folder, sorted so the preview order is stable.

## Parameters or fields

- `mod_dir`: the staged mod folder.

## Returns

The sorted paths of the field files. Other files such as `modinfo.json` are left out.

## Errors

Returns an error when the folder cannot be read.

## Example

_Illustrative only._
