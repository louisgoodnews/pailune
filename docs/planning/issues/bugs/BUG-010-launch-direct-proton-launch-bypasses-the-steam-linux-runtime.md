---
id: BUG-010
type: bug
title: "Launch: Direct Proton launch bypasses the Steam Linux Runtime (require_tool_appid 4183110),…"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-005]
duplicate_of: null
references: [docs/audit.md#a-10]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-010: Launch: Direct Proton launch bypasses the Steam Linux Runtime (require_tool_appid 4183110),…

## Summary

Direct Proton launch bypasses the Steam Linux Runtime (`require_tool_appid 4183110`), Steam Cloud sync and the overlay, and misses `STEAM_COMPAT_INSTALL_PATH`/`STEAM_COMPAT_LIBRARY_PATHS`.

## Acceptance criteria

- [x] Run through the SLR entry point, or write the launch options to Steam and launch through Steam; at least warn.

## Resolution

Delivered, recorded in docs/board.md: A-10 Direct launch through the Steam Linux Runtime tool chain + Steam compat env.

## Notes

Legacy ID A-10 from docs/audit.md. Epic: EPIC-005.
