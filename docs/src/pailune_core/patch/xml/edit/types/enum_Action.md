# `Action`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/types.rs:13`
- **Visibility:** `pub`

## Purpose

What to do with a selected element.

## Parameters or fields

- `Replace(String)`: replace the whole element with this markup.
- `Append(String)`: add this markup as the last child.
- `Prepend(String)`: add this markup as the first child.
- `Inner(String)`: replace the content between the tags.
- `Before(String)`, `After(String)`: add this markup beside the element.
- `Remove`: remove the element.
- `SetAttr(String, String)`: set an attribute to a value.
- `RemoveAttr(String)`: remove an attribute.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
