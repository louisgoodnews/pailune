# `Compound`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:9`
- **Visibility:** private

## Purpose

One compound selector, such as `div.a#b[x=y]`: an optional tag, an optional id, the classes it needs, and the attributes it needs.

## Parameters or fields

- `tag`: the tag name in lower case, or `None` for any tag.
- `id`: the required id.
- `classes`: the classes an element must carry.
- `attrs`: the attribute names, each with an expected value or `None` for presence only.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
