---
id: EPIC-000
type: epic
title: "<Epic title>"
status: backlog            # backlog | ready | in-progress | blocked | done | dropped
resolution: null           # completed | duplicate | obsolete | wont-do; required when done or dropped
priority: medium           # critical | high | medium | low
milestone: MS-000          # or null
blocked_by: []             # IDs that must be closed first
blocks: []                 # IDs waiting on this item
relates_to: []             # related IDs
duplicate_of: null         # ID; set when resolution is duplicate
references: []             # ADRs, docs, URLs
commits: []                # commit SHAs that delivered or changed this item
pull_requests: []          # PR numbers, e.g. [12]
labels: []
created: YYYY-MM-DD
updated: YYYY-MM-DD
---

# EPIC-000: <Epic title>

## Summary

What larger outcome this epic delivers and why it matters.

## Acceptance criteria

- [ ] Criterion that proves the epic is done

## Resolution

When closed: what was delivered. When dropped: why the work is no longer wanted.

## Notes

Context, links to ADRs or architecture docs, open questions.
