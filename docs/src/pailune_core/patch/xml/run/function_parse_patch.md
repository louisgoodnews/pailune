# `parse_patch`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/run.rs:13`
- **Visibility:** `pub`

## Purpose

Reads a patch in either form. Text that starts with `{` is read as JSON, and any other text as an `<xml-patch>` document.

## Parameters or fields

- `patch`: the patch text, with any byte order mark and leading space removed.

## Returns

The operations in order.

## Errors

The JSON parse error, or the message from `xml_ops` or `json_ops`, as text.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
