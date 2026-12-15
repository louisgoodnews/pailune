---
id: BUG-021
type: bug
title: "Nexus: API registration is not complete before public release"
status: open
resolution: null
severity: minor
priority: medium
story: null
task: null
milestone: MS-005
blocked_by: []
blocks: [STORY-033, STORY-034]
relates_to: [EPIC-017]
duplicate_of: null
references: [docs/audit.md#a-21]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-021: Nexus: API registration is not complete before public release

## Summary

Rate-limit handling is done: `src/nexus/limits.rs` reads the `X-RL-*` headers and `src/nexus/api.rs` checks the budget before each call. Registration under the Nexus Mods API acceptable use policy is still open, and a public release needs it (DEC-020).

## Acceptance criteria

- [ ] See the finding; the fix is in the audit.

## Resolution

Open: registration under the Nexus Mods API acceptable use policy before a public release. Rate-limit handling is done.

## Notes

Legacy ID A-21 from docs/audit.md. Epic: EPIC-017.
