---
id: STORY-027
type: story
title: "Health check (Doctor)"
status: done
resolution: completed
priority: high
epic: EPIC-019
milestone: MS-006
blocked_by: []
blocks: []
relates_to: [EPIC-002]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-027: Health check (Doctor)

## Summary

Orphan links, stale .bak files and a mismatched 0.papgt are found only by chance. Add a read-only check that reports them, and repairs only with confirmation.

## Acceptance criteria

- [x] The check finds orphan links, stale .bak files and a mismatched 0.papgt.
- [x] It is read-only by default.
- [x] Repairs run only after confirmation, through the existing unlink and journal rules.

## Resolution

Delivered in `src/doctor/`. `scan` reads the game installation and reports four kinds of finding:
orphan links (a recorded link whose staged source is gone), dangling links (an unrecorded symlink
that points nowhere), stale `.bak` files (a `.bak` no link record refers to, or a metadata snapshot
older than the installed game) and a `0.papgt` that cannot be parsed or disagrees with a group's
`0.pamt` checksum. Only orphan links and `0.papgt` are repairable. `repair` takes a `Confirmed`
value, unlinks orphans with `symlink::undeploy::undeploy_links` through the journal, and restores
`0.papgt` from its snapshot only when no link is deployed and the snapshot passes the same check.

The `doctor` CLI command is read-only and runs while the window is open. Tests live in
`src/doctor/tests/`.

Left open:

- Repair is not wired to the window or to a job yet. The command line reaches it: `pailune doctor
  --repair` lists the steps, and `pailune doctor --repair --yes` runs them under the instance lock,
  through the journal and the undeploy rules (`src/cli/engine/doctor.rs`). The `--yes` flag is the
  confirmation; without it nothing changes.
- Stale `.bak` files and dangling links are reported, never removed. A `.bak` may be the only copy of
  a vanilla file, so removing it needs a person.
- The walk covers six levels below the game directory. Working links that no record accounts for
  are not reported, because they cannot be told apart from links the user made.
- The MCP server does not expose `doctor`.

## Notes

Main risk: False positives. Start read-only and report only.

Depends on: The symlink journal and the PAMT checker.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
