---
id: TASK-000
type: task
title: "<Task title>"
status: backlog            # backlog | ready | in-progress | blocked | done | dropped
resolution: null           # completed | duplicate | obsolete | wont-do; required when done or dropped
priority: medium           # critical | high | medium | low
story: STORY-000           # or null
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

# TASK-000: <Task title>

## Description

What needs to be built or changed, and where (crate, module, file).

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated
- [ ] `scripts/check.sh` passes
- [ ] Docs updated if behaviour changed

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.

## Notes

Implementation hints, links, decisions made.
