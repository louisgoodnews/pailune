# `add_missing`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/mod_engine/requirements.rs:62`
- **Visibility:** `pub`

## Purpose

Adds the missing requirements of each mod to the conflict report, which is how the mod list gets them. It runs in the conflict analysis job, so the UI never reads `modinfo.json` while drawing.

## Signature

```rust
pub fn add_missing(report: &mut ConflictReport, staging: &Path, registry: &Registry)
```

## Parameters or fields

- `report`: the conflict report to extend; each affected mod gets its `missing` list set.
- `staging`: the staging folder holding each mod's folder.
- `registry`: the installed mods.

## Returns

Nothing. Mods without missing requirements are left out of the report.

## Errors

Cannot fail. Each missing set is logged as a warning.

## Notes

Warn only: a missing requirement never stops deploy or apply. See the `missing` field of `ModConflicts` in `src/mod_engine/conflicts.rs`.
