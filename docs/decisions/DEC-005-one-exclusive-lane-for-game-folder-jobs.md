# DEC-005: One exclusive lane for game-folder jobs

- **Status:** accepted
- **Formerly:** D-05 in `docs/decisions.md` (same number; code and docs may still cite D-05)

**Decision.** Jobs that change the game folder or Pailune's whole state run on one dedicated
thread in submission order; everything else runs on a small shared pool.
**Why.** Ordering is what users expect ("delete, then apply"), two deploys can never interleave,
and long downloads never block an Apply.
