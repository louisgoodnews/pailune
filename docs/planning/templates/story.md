---
id: STORY-000
type: story
title: "<Story title>"
status: backlog            # backlog | ready | in-progress | blocked | done | dropped
resolution: null           # completed | duplicate | obsolete | wont-do; required when done or dropped
priority: medium           # critical | high | medium | low
epic: EPIC-000             # or null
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

# STORY-000: <Story title>

## User story

As a `<role>`, I want `<capability>`, so that `<benefit>`.

## Acceptance criteria

- [ ] Given `<context>`, when `<action>`, then `<result>`

## Resolution

When closed: what was delivered. When dropped: why the story is no longer wanted.

## Notes

Design considerations, dependencies, links.
