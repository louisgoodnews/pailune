# DEC-024: Shared build target for the EPIC-003 and EPIC-004 deployment

- **Status:** accepted
- **Date:** 2026-12-17
- **Decided by:** project owner (coordinator: the session that deployed the agents)
- **Research:** none
- **Items affected:** GAP-001, EPIC-003, EPIC-004
- **ADR:** none

## Question

Where do the agents of this deployment build, so that they share one build cache as
[CONTRACT.md](../agents/CONTRACT.md) section 6 requires?

## Options

1. A separate target directory per worktree. Simple, but every worktree compiles the whole
   dependency tree again, which takes minutes and a lot of disk.
2. One target directory for the whole deployment, in the main checkout. Shared cache, builds run
   only in waves, so the directory is not used by two builds at once.

## Decision

Option 2. Every agent of this deployment builds with:

```sh
export CARGO_TARGET_DIR=/home/louisgoodnews/Dokumente/pailune/target
```

The main checkout's `target/` is git-ignored, so nothing is committed.

## Rationale

The contract asks for one cache. The waves already keep builds apart, so a shared directory does
not add contention. Disk is the scarcer resource here, so a single cache is the better use of it.

## Consequences

Builds are serialised by waves. A build that needs a clean cache has to say so in its `READY` entry.
