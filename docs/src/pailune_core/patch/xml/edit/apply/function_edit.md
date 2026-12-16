# `edit`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/apply.rs:13`
- **Visibility:** `pub`

## Purpose

Builds the text edit that performs one action on one element. `Replace` covers the whole element, and `Remove` covers its lines when nothing else shares them. `Append` and `Prepend` insert inside the element, and turn a self-closing element into one with content. `Before` and `After` insert beside it. `SetAttr` replaces an existing value or adds the attribute, and `RemoveAttr` removes the attribute's text.

## Parameters or fields

- `text`: the document text.
- `element`: the element the action applies to.
- `action`: the action.

## Returns

The `Edit` that performs the action.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
