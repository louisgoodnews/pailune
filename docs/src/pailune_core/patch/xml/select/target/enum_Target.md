# `Target`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/target.rs:7`
- **Visibility:** `pub`

## Purpose

How a patch names the elements it changes.

## Parameters or fields

- `XPath(String)`: a selection path.
- `Id(String)`: `#value`, matching an `id` attribute.
- `Class(String)`: `.value`, matching one class word.
- `Find { tag, key }`: an element with this tag whose identity attribute equals the key.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.

## Notes

`Target::parse` reads the `at` form: `#id`, `.class`, or anything else as an XPath.
