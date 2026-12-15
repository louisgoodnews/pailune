# Owner decisions: research recommendations

- **Date:** 2026-12-15
- **Requested by:** the project owner, after the Phase 20–23 research (docs/research/roadmap-expansion-phase-20-plus.md)
- **Method:** a research agent read the repository and the web sources it cites. It did not run `cargo test`.
- **Outcome:** the owner adopted all five recommendations. See DEC-019 to DEC-023.

## 1. Data-table overlay question

Recommendation: keep it open until one repeat of `local/test-mods/TESTING.md` on the current build,
with the control result and the Apply log line recorded in `docs/paz-format.md`. Then align
`board.md`, `priority-list.md` and BUG-001.

Evidence: `board.md` and `priority-list.md` disagree. `paz-format.md` marks the header-fix build as
unverified in game. BUG-001 is open. `data/table-layouts.json` cites the earlier run, not this build.

## 2. Nexus write actions (endorse and track)

Recommendation: conditional yes. Conditions: registration (BUG-021) complete first, and no personal
key in the public build; each write behind an explicit click; no batch or background calls; writes go
through `limits::allow`; the user is told that endorse and track act on their account; BUG-021's summary
corrected.

Evidence: the Nexus API acceptable use policy requires registration and user-initiated key use
(help.nexusmods.com article 114, cited by the agent; not fully read). `src/nexus/limits.rs` already
reads `X-RL-*` headers, so the rate-limit part of BUG-021 is done. `src/nexus/api.rs` has no write
endpoint yet.

## 3. Requirements metadata (P6)

Recommendation: option (a). An optional `requires` list of plain strings in `modinfo.json`, warn on a
missing item, never block. Unknown keys are already ignored by the readers. Unify the two writers
(`src/mod_engine/package.rs`, `src/visual/compiler.rs`) into one function. Do not adopt Thunderstore
dependency strings yet.

Evidence: `src/patch/parse.rs` reads `modinfo.json` with `Value` lookups, so unknown keys are tolerated.
Thunderstore's `manifest.json` lists dependencies and the manager installs them automatically, which
conflicts with DEC-008 (network only on request).

## 4. Next table families (P12)

Recommendation: `wantedinfo` first (35 records, `_increasePrice` fixed, a template and a node exist),
then `breakableobjectinfo`, `aidialogtypeinfo` and `gameplayvariableinfo`. One table per release,
each with an in-game test.

Evidence: `data/table-layouts.json` has 23 tables and 134 fields. The docs say 21 tables, 129 fields
and 38 editable. The count drift is recorded as GAP-004.

## 5. Windows, macOS and Steam Deck deferral

Recommendation: keep deferred. Do the zero-hardware steps now: state in the docs that the CI matrix
compiles only, mark CI artifacts as not tested in game, and document Deck as Linux with the Proton
path, untested on Deck. Whether the CI test step should gate is left to the owner.

Evidence: `.github/workflows/ci.yml` has `continue-on-error: true` on the matrix test step.
`src/platform/windows.rs` says "Not yet tested with the game".

## Not verified

- The full Nexus policy text, including any clause on endorse and track.
- Whether Nexus grants write scopes to registered apps.
- The header-fix build's in-game result.
- The cause of the 21 versus 23 table count.
