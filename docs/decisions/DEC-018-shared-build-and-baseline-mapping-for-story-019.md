# DEC-018: Shared build directory and baseline mapping for the STORY-019 deployment

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** COORD (the coordinator's default under the contract, the project owner's request)
- **Research:** none. The choice follows docs/agents/BUILDS.md and CONTRACT.md, sections 5 and 6.
- **Items affected:** [STORY-019](../planning/issues/stories/STORY-019-split-rs-files-over-150-lines.md), [EPIC-018](../planning/issues/epics/EPIC-018-code-restructuring-to-comply-with-the-coding-rules.md)
- **ADR:** none

## Question

Where do the worktrees of the STORY-019 deployment build, and how do the source baseline keys follow
files that move?

## Options

1. **One target directory for all worktrees**, the main checkout's `target/`. Cargo locks it, so
   builds wait for each other. Shared cache, less disk.
2. **One target directory per worktree.** No waiting, but five full dependency builds at once.

## Decision

1. Option 1. Every agent of this deployment builds with
   `CARGO_TARGET_DIR=/home/louisgoodnews/Dokumente/pailune/target`, and the build lock of BUILDS.md
   section 3 still applies.
2. **Baseline keys.** `scripts/source/baseline.txt` keys include the file path, so moving an item
   changes its key. Agents MUST NOT edit the baseline. Each agent records every moved item in a file
   outside the repository (`old_file, new_file, kind, name`). After the merge, the coordinator
   rewrites the moved keys in the baseline from those records and then removes the entries for
   files that no longer exceed 150 lines.

## Rationale

The shared cache avoids five full builds of the dependency tree. The baseline rule keeps the ratchet
honest: a moved item is the same debt at a new path, so the coordinator records the move rather than
letting it count as new.

## Consequences

- Builds happen only in waves (CONTRACT.md, section 6).
- Until the baseline is rewritten, `scripts/check.sh` reports moved items as new problems. That is
  expected for the wave, and the coordinator fixes it at merge time.
