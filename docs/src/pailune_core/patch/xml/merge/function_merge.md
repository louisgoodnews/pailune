# `merge`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/merge.rs:109`
- **Visibility:** `pub`

## Purpose

Merges a merge document into an XML text. A document with a single `xml-merge` wrapper has the children of the wrapper used as its merge elements. Each merge element is matched by tag and identity, and the result is written with the edits found.

## Parameters or fields

- `base`: the XML text.
- `patch`: the merge document.

## Returns

The merged text and the counts of applied and missed merge elements. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
