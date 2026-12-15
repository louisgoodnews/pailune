# `MODINFO_FILE`

- **Kind:** const
- **Crate:** `pailune`
- **Source:** `src/mod_engine/requirements.rs:11`
- **Visibility:** private

## Purpose

The name of the metadata file at a mod's root that may declare requirements.

## Value

`"modinfo.json"`

## Notes

Read by [`declared`](function_declared.md). Other manifest names (`mod.json`, `manifest.json`) are not read for requirements.
