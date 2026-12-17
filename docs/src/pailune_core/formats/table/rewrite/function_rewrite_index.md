# `rewrite_index`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/rewrite.rs:9`
- **Visibility:** `pub`

## Purpose

Rewrites a table index after its body has changed size. Each record offset moves by the total of the shifts that come before it, and for the installed form each record size is recomputed from its moved start and end.

## Parameters or fields

- `header`: the index bytes to rewrite.
- `body`: the body before the shifts apply.
- `shifts`: `(splice_offset, delta)` pairs. A delta applies to every record that started after its splice offset.

## Returns

The rewritten index bytes, or `None` when the index cannot be read.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
