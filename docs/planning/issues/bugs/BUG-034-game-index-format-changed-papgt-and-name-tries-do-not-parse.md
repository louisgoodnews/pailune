---
id: BUG-034
type: bug
title: "Game index format changed: PAPGT and name tries do not parse"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/paz-format.md]
commits: []
pull_requests: []
labels: [format, papgt, pamt]
created: 2026-12-15
updated: 2026-12-15
---

# BUG-034: Game index format changed: PAPGT and name tries do not parse

## Summary

The installed game writes `meta/0.papgt` without the 12-byte checksum header and writes
`0.pamt` name and folder tries as LEB128 parent deltas. Pailune read neither, so 11 of 22 real-game
tests failed with `0.papgt checksum mismatch` or `truncated data`.

## Acceptance criteria

- [x] `meta/0.papgt` in the current layout parses; the legacy layout still parses.
- [x] Name and folder tries in the current layout resolve to the same names as before.
- [x] Pailune never writes the current layout: the PAPGT and PAMT rewrite paths refuse it.

## Resolution

Fixed. The layout is chosen per file or block from its bytes, not from the build number. See
`docs/paz-format.md` §4.1.1 and §5.2.

## Notes

Verified on the installed game (Steam app 3321460). The 64-byte PAPGT trailer and the leading
u32 are preserved as opaque values and not interpreted. Pailune does not write the current layout
because the trailer is not understood.
