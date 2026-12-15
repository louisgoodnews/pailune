---
id: STORY-014
type: story
title: "MCP server for agentic use"
status: done
resolution: completed
priority: high
epic: EPIC-012
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/audit.md, docs/board.md]
commits: []
pull_requests: []
labels: [legacy-import, owner-request]
created: 2026-10-25
updated: 2026-12-15
---

# STORY-014: MCP server for agentic use

## Summary

A command-line mode that exposes Pailune's actions as Model Context Protocol tools, so agents can manage mods without the window.

## Acceptance criteria

- [x] MCP server for agentic use (M–L)

## Resolution

Delivered, recorded in docs/board.md: B-14 command line and MCP (`src/cli/`, `src/mcp/`): 25 commands with `--json` and exit codes, `--yes` for irreversible ones; read-only commands read the database (work with the window open), changing ones drive a headless `PailuneApp` under the instance lock (

## Notes

Legacy ID B-14 from docs/audit.md (addendum). Size M–L.
