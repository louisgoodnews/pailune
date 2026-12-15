# `plan`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/dry_run.rs:7`
- **Visibility:** `pub`

## Purpose

Describes, one sentence each, the steps `repair` would take for a list of findings: one unlink per orphan link and at most one `0.papgt` restore. It changes nothing, so the user can read the plan before confirming.

## Parameters

- `findings`: the result of `scan`. Findings that have no repair are left out.

## Returns

The steps in the order `repair` runs them. An empty list when nothing is repairable.

## Notes

Used by the dry run in `src/cli/read/health.rs`. The `0.papgt` step may still be skipped by `repair` when the snapshot cannot be used; the step says so. See `docs/src/pailune/doctor/repair/function_repair.md`.
