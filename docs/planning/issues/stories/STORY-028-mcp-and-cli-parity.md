---
id: STORY-028
type: story
title: "MCP and CLI parity"
status: backlog
resolution: null
priority: medium
epic: EPIC-020
milestone: MS-006
blocked_by: [STORY-024, STORY-026]
blocks: []
relates_to: [EPIC-012]
duplicate_of: null
references: [docs/research/roadmap-expansion-phase-20-plus.md]
commits: []
pull_requests: []
labels: [research, expansion]
created: 2026-12-15
updated: 2026-12-15
---

# STORY-028: MCP and CLI parity

## Summary

The MCP server has 30 tools, none for the Data Browser, the Creator or Nexus lookup, and the docs say 24. Add those tools and fix the count.

## Acceptance criteria

- [ ] The Data Browser, Creator and Nexus lookup are reachable from the CLI and MCP.
- [ ] Tools that change the game folder keep confirm: true.
- [ ] The tool count in the docs matches the code.

## Resolution

Not started.

## Notes

Main risk: Agents triggering game-folder jobs. Keep the confirm rules.

Depends on: STORY-024 and STORY-026.

Source: docs/research/roadmap-expansion-phase-20-plus.md, proposal of the same name.
