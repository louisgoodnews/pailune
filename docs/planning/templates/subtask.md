---
id: SUB-000
type: subtask
title: "<Subtask title>"
status: backlog            # backlog | ready | in-progress | blocked | done | dropped
resolution: null           # completed | duplicate | obsolete | wont-do; required when done or dropped
priority: medium           # critical | high | medium | low
task: TASK-000             # parent task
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

# SUB-000: <Subtask title>

## Step

One concrete action, small enough to finish in a single sitting.

## Done when

- [ ] Observable result that confirms the step is complete

## Resolution

When closed: what changed. When dropped: why.
