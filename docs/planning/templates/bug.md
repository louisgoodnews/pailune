---
id: BUG-000
type: bug
title: "<Short description of the defect>"
status: open               # open | in-progress | blocked | fixed | wont-fix
resolution: null           # fixed | duplicate | cannot-reproduce | obsolete | wont-fix; required when fixed or wont-fix
severity: major            # critical | major | minor | trivial
priority: medium           # critical | high | medium | low
story: null                # or STORY-000
task: null                 # or TASK-000
milestone: null            # or MS-000
blocked_by: []             # IDs that must be closed first
blocks: []                 # IDs waiting on this item
relates_to: []             # related IDs
duplicate_of: null         # ID; set when resolution is duplicate
references: []             # ADRs, docs, URLs
commits: []                # commit SHAs that fixed or changed this item
pull_requests: []          # PR numbers, e.g. [12]
labels: []
created: YYYY-MM-DD
updated: YYYY-MM-DD
---

# BUG-000: <Short description of the defect>

## Observed behaviour

What happens.

## Expected behaviour

What should happen, and where that is specified.

## Steps to reproduce

1.
2.

## Environment

- Commit or version:
- OS / toolchain (`rustc --version`):

## Root cause

Filled in once known.

## Resolution

Summarise the fix and link the commit or PR. Include the regression test that covers it.
For `duplicate`, name the original. For `cannot-reproduce`, list what was tried.
