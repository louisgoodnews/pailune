# Roadmap expansion: Phase 20 and later

- **Status:** research input, not a decision. The owner decides what enters the roadmap.
- **Date basis:** project docs as of 2026-12-15.
- **Method:** read-only research. Capabilities were checked against `src/` by grep and reading.
  `cargo test` and the app were not run.

## Summary

1. The core is implemented and mostly tested: safe deployment, archive overlay, data tables, Nexus,
   save tools, CLI/MCP, FOMOD and the SDK.
2. The main gaps are in the newer features. The Visual Creator cannot reopen a saved graph, applies
   without a dry run, and the in-place route has no UI to roll back to an older version.
3. The MCP server exposes 30 tools, not the 24 the docs state. It has no tools for the data browser,
   the visual creator or Nexus lookup.
4. MO2, Vortex and r2modman have mod dependency metadata, and Pailune does not.
5. Recommended order: four small safety and usability items in Phase 20, then MCP parity and
   dependency metadata, then Nexus write actions and collection archives. Windows/macOS and Steam Deck
   stay deferred.

## 1. Capability baseline

| Area | Works today | Partial | Missing | Where |
|---|---|---|---|---|
| Staging and import | zip/7z/rar/loose, atomic rename, Nexus-aware updates, trash with undo | Variant detection heuristic | Mod dependencies/requirements | `src/mod_engine/`, `src/jobs/tasks/staging.rs` |
| Deployment and safety | Write-ahead journal, exact unlink, `.bak`, FIFO game lane, single instance, copy/hardlink fallback (D-11) | Copy/hardlink stamps tested on Linux only | Pre-Apply plan preview as a general feature | `src/symlink/`, `src/instance.rs`, `src/platform/` |
| Archive overlay (groups 0100+) | Byte-patch JSON, RAW, DDS, CSS/XML/HTML patches, value conflicts | Compressed partial storage ("not supported yet") | Insert into tables | `src/overlay/`, `src/patch/`, `src/paz/extract.rs` |
| In-place route (D-14) | Audio/XML routing, base snapshot, version snapshots, revert to vanilla | No UI to roll back to version N (`Store::restore` only called with 0) | Version rollback UI | `src/inplace/`, `src/jobs/tasks/deploy.rs` |
| Data tables and format 3 | 21 verified layouts, Data Browser, field edit, dry run, rebase | Format 3.1 `match` refused for some ops; only some fields proven | Layout re-check report per game build | `src/tables/`, `src/patch/dry_run.rs`, `src/ui/views/data_browser.rs` |
| Visual Creator (Phase 19) | Canvas, typed sockets, cycle check, 3 templates, live diff, Apply, Test (Launch), ZIP export | Graph in memory only; `graph.json` written to staging but never reloaded | Save/reopen projects; dry run before Apply; undo | `src/visual/`, `src/ui/views/creator.rs`, `src/ui/actions/creator.rs` |
| JSON mod creation (B-16) | Wizard, editor, test loop, packaging | Nexus upload is manual (zip only) | Upload automation | `src/ui/views/create_mod.rs`, `src/ui/views/package_mod.rs` |
| ASI/SDK (B-17, D-15) | Scaffold Rust/MinGW, build, stage, plugin log | Loader never installed by Pailune (warning only) | Debug-loop automation | `src/sdk/`, `src/steam/launch_config.rs` |
| Nexus | Key, premium fetch, nxm (confirmed), collection install/update, rate limits, MD5 | No endorse, track or comment; no mod search; collection archive unsupported | Write actions; collection archive | `src/nexus/api.rs`, `src/nexus/collection/` |
| Saves (B-07) | Decode, inspector, edit fixed and variable-length, backups before Play | Edits need the game closed (by design) | Save diff | `src/savefile/`, `src/save_backup/` |
| Backups | App backup, daily retention, restore with safety copy | None found | Scheduled offsite export | `src/app_backup/` |
| Onboarding and UX | Guide, F1, UX rules, WCAG-checked palettes | None found | Gamepad/Deck layout | `src/ui/guide/`, `docs/ux-principles.md` |
| CLI and MCP | About 25 CLI commands with `--json`; 30 MCP tools | No CLI/MCP for Data Browser, Creator, Nexus lookup | Parity | `src/cli/mod.rs`, `src/mcp/tools/` |
| Platforms | Linux complete; Windows/macOS compiled in CI | Unverified on real systems (no hardware) | Real testing (B-08) | `src/platform/` |

Count caveat: 213 `#[test]` attributes and 26 `#[ignore]` were found by grep. README says 187 tests,
so the docs are stale on this point.

## 2. Gaps and opportunities

**Gaps revealed by docs and code**

- Creator graphs are lost on restart and cannot be reopened, although `src/visual/compiler.rs` promises
  "round-trip editing".
- `ApplyGraph` compiles, writes staging, and runs Apply in one step (`src/ui/actions/creator.rs`). There
  is no dry run against the installed game first, unlike JSON mods.
- D-14 promised "Revert to vanilla / Roll back to version N"; only the vanilla revert is wired.
- `docs/roadmap.md` names the template "Loot Bounty"; the UI says "Hunting & Animal Yields". Needs
  checking in `src/visual/templates.rs` and `src/ui/views/creator.rs`.
- No general way to see which mods depend on or require each other; FOMOD conditions only work inside
  one mod.
- MCP has no way to report Nexus budget or list updates for review, although `check_updates` exists.

**Comparable tools**

- Mod Organizer 2: profiles, a virtual file system that keeps the game folder clean, plugin load order.
  https://github.com/Modorganizer2/modorganizer/releases
- Vortex: conflict detection across mod types, plugin sorting, collections with curator-chosen file
  versions. https://github.com/Nexus-Mods/Vortex/releases
- r2modman: profiles with export/import, dependency strings in Thunderstore packages.
  https://github.com/ebkr/r2modmanPlus
- Nexus collections (pre-release design): bundle a mod list, conflict rules, load order and version
  policy without redistributing files.
  https://www.nexusmods.com/bluereflectionsecondlight/news/14568
- Local analysis already in the repo: `docs/research/jmm-comparison.md`, `docs/research/dmm-analysis.md`.

## 3. Proposed features

Ordered small and independent first. Sizes are S / M / L as in the priority list.

| # | Name | User problem | Builds on | Size | Depends on | Main risk | Phase |
|---|---|---|---|---|---|---|---|
| P1 | Reopen and save creator projects | Work lost on restart; a created mod cannot be edited later | `visual/graph.rs` JSON round-trip, `graph.json` in staging | S | none | Overwriting a staged mod; use a separate project folder | 20 |
| P2 | Dry run before creator Apply | Creator can deploy a mod the game would refuse | `patch/dry_run.rs`, creator `ApplyGraph` | S | P1 optional | Low; dry run only reads | 20 |
| P3 | In-place version rollback UI | D-14 promise unfulfilled; no return to an older state short of Unlink all | `inplace/store.rs` `restore(n)`, `versions()` | S–M | none | Restoring archive indexes; confirm first; exclusive job | 20 |
| P4 | Health check ("Doctor") | Orphan links, stale `.bak`, mismatched `0.papgt` found only by chance | `symlink/` journal, `paz::pamt_check`, `backup/` | S–M | none | False positives; read-only by default, repairs only with confirm | 20 |
| P5 | MCP and CLI parity | 30 tools, none for data browser, creator or Nexus lookup | `cli/ops.rs`, `mcp/tools/` | M | P1, P3 | Agents triggering game-folder jobs; keep `confirm: true` rules | 21 |
| P6 | Mod requirements and conflicts metadata | Users miss that a mod needs another (ASI loader, base mod) | `modinfo.json`, `mod_engine/conflicts.rs` | M | none | Schema change; additive only, warn never block | 21 |
| P7 | Game-update layout report | After a patch, users do not know which table mods still apply | `tables/` verify, update detection, `0.paver` | M | none | Wrong verdict; report only, never deploy | 21 |
| P8 | Pre-Apply change preview for all mods | Apply changes are not visible before they happen | creator diff view, `mod_engine/plan.rs` | M | P2 | Preview diverging from actual plan; use the same plan object | 21 |
| P9 | Non-Nexus update sources (URL feed) | Only Nexus mods can be checked for updates | `nexus/updates.rs` pattern | M | P6 | Untrusted downloads; confirm and hash | 22 |
| P10 | Nexus endorse and track (write actions) | No endorsement or tracking, which users expect | `nexus/api.rs` | M | A-21 registration, API scope check | Writes to the user's account; confirm each time; AUP | 22 |
| P11 | Collection archive support | Collections install only without curator rules and installer choices | `nexus/collection/`, FOMOD | L | A-21, authenticated API access, P6 | Unverified API format; design still in preview | 23 |
| P12 | More creator node types, one verified table at a time | Creator covers only 3 table families | `tables/` layouts, `visual/compiler.rs` | M each | P7 | Per-table byte risk; each needs an in-game test (A-01 method) | 23 |

Deferred, not proposed for phase work: Steam Deck/gamepad UI (no hardware) and Windows/macOS
validation (B-08, no hardware).

## Proposed Phase 20+ sequence

- **Phase 20 (S, independent):** P1, P2, P3, P4.
- **Phase 21 (M):** P5, P6, P7, P8. P5 depends on P1 and P3.
- **Phase 22 (M, Nexus-facing):** P9, P10. Gated on A-21.
- **Phase 23 (L):** P11, P12.

## 4. Decisions the owner must make

1. **Close the data-table overlay question.** Board says in-game tests 1–4 passed. Recommendation:
   confirm and close it, so P12 need not add an in-place table route.
2. **Allow Nexus write actions (P10) at all.** Recommendation: yes, with a confirm per action and only
   after A-21 registration.
3. **Metadata schema for requirements (P6).** Recommendation: extend `modinfo.json` additively, do not
   adopt a community format.
4. **Which table families come next (P12).** Recommendation: only from the 21 proven layouts, one per
   release, each with an in-game test.
5. **Keep Windows/macOS and Deck deferred.** Recommendation: yes, until hardware is available.

## Not verified

- `cargo test` and the app were not run; test counts come from grep.
- In-game status of tests 2–4 comes from `docs/board.md`, not from a run.
- Competitor feature details come from release notes and search snippets, not official docs.
  r2modman's dependency behaviour is unconfirmed.
- The Nexus collection design is a preview post and may have changed.
- Whether per-mod notes or tags exist in the UI was not confirmed.
- Whether `ApplyGraph` runs on the UI thread was assumed from reading, not checked.
- The "Loot Bounty" vs "Hunting & Animal Yields" naming needs a check.
- Assumed the `Store::restore` call sites found by grep are the only ones.

## Planning items

Created on 2026-12-15 from this report. Owner decisions are still open.

| Phase | Epic | Stories |
|---|---|---|
| 20 | EPIC-019 | STORY-024 (P1), STORY-025 (P2), STORY-026 (P3), STORY-027 (P4) |
| 21 | EPIC-020 | STORY-028 (P5), STORY-029 (P6), STORY-030 (P7), STORY-031 (P8) |
| 22 | EPIC-021 | STORY-032 (P9), STORY-033 (P10) |
| 23 | EPIC-022 | STORY-034 (P11), STORY-035 (P12) |

The milestone is MS-006. The dependencies in the report are recorded as blocked_by and blocks links.
