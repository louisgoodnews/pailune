---
id: BUG-024
type: bug
title: "Nexus: Expired nxm links give a misleading error"
status: fixed
resolution: fixed
severity: minor
priority: medium
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-004]
duplicate_of: null
references: [docs/audit.md#a-24]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-024: Nexus: Expired nxm links give a misleading error

## Summary

Expired `nxm` links give a misleading error; only the first mirror is tried; `.part` files are left behind; no resume; no size/MD5 check.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-24 downloads resume with HTTP ranges (up to 4 attempts) and are verified with Nexus' `md5_search` (a hash registered for another file fails; an unknown hash is noted). | A-24 (part) downloads are checked against Nexus' exact file size before staging.

## Notes

Legacy ID A-24 from docs/audit.md. Epic: EPIC-004.
