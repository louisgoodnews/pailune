# `repair`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/doctor/repair.rs:64`
- **Visibility:** `pub`

## Purpose

Repairs the repairable findings. Orphan links are unlinked through the undeploy rules and the journal, after their source is checked again. `0.papgt` is restored only when no link is deployed and the snapshot is current and passes the same check.

## Parameters

- `info`: resolved game paths.
- `manifest`: the recorded links; updated in place.
- `journal`: receives each reverted link.
- `findings`: the scan results; findings other than orphan links and `PapgtMismatch` are ignored.
- `_confirmed`: proof of user confirmation.

## Notes

Part of the health check in `src/doctor/`. See STORY-027 (`docs/planning/issues/stories/STORY-027-health-check-doctor.md`).
