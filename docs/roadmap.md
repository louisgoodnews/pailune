> Legacy plan, imported into [docs/planning/](planning/README.md) on 2026-12-15 (see [EPIC-001](planning/issues/epics/EPIC-001-align-with-agentic-starter-template.md)). The planning items are the tracker now; this file is kept as the historical record of the same IDs (A-xx, B-xx, D-xx).

# Pailune roadmap

Derived from [audit.md](audit.md) (IDs `A-xx`, owner requests `B-xx`). Since 2026-10-25 work is
ordered **small before large**: quick, independent items first, then medium features, then
the large reworks that build on them. Day-to-day status lives in [board.md](board.md).

## Completed phases

1. **Data safety** — write-ahead link journal, single-instance lock, exact reverts (A-02…A-06).
2. **Staging & downloads** — atomic staging, download client, case-insensitive paths (A-04…A-09, A-20).
3. **Mods in the archives** — reader, overlay (verified in game), textures, byte-patch JSON,
   CSS patches, archive conflicts (A-01 core).
4. **Game lifecycle** — Steam detection, setup dialog, update recovery (A-14, A-15, A-18, A-26).
5. **Nexus** — hardened `nxm`, handler forwarding, update chain, collections, rate limits (A-12…A-17, A-21, A-23).
6. **Launch** — Steam Linux Runtime chain, wrappers, detection (A-10, A-11, A-27).
7. **Quality** — job lanes, UI tests, packaging, CI, license, logs (A-19, A-22, A-29…A-31, A-33).

8. **Small items** — style fixes, MD5 + resumable downloads, recoverable deletes (A-32, A-24, B-06).
9. **Medium features** — backups, settings menu, onboarding, save-game backups, AppImage
   (B-01, B-02, B-03, A-28 part, A-29).
10. **Reworks** — evidence-based UI/UX rework, full documentation (B-04, B-05).

## Phase 11 — Project hygiene (S)

- B-09 `CONTRIBUTING.md`.
- B-10 `CODE_OF_CONDUCT.md`.
- B-15 Move a mod to a load-order number.
- B-11 Issue and pull request templates.

## Phase 12 — Medium features (M)

- B-12 Portable mod lists: export/import with variants, Nexus origins and collections;
  offer to download what is missing.
- B-14 Headless core + CLI, then an MCP server (`pailune mcp`) on top of it.
- B-08 (step 1) Platform layer: move Linux-specific code behind a `Platform` trait.

## Phase 13 — Research

- B-07 Save format: read-only decoding and documentation (`docs/save-format.md`).
- B-13 Script bridge: report and decision record before any code.

## Phase 14 — Remaining large items (L)

- A-01 rest: XML/HTML patches, new texture ids, table inserts, field-name JSON (format 3).
- A-28 FOMOD-style installer scripts.
- B-07 (step 2) Save viewer, then editing once re-encoding is proven byte-identical.
- B-08 (step 2) Windows and macOS support (deployment strategy per platform, packaging).
- B-13 (step 2) Bridge installation, if the research says it is viable.

## Phase 15 — Pailune as a modding tool (D-13)

Mods are created as ordinary staged mods, so everything Pailune does for installed mods (Apply,
undo, conflicts, logs) works for them while they are being made.

### B-16 JSON mod creation (first)

1. **New JSON mod** — *Create mod* asks for name, author, version and description and starts an
   empty mod in staging; it opens in the JSON editor. *(S)*
2. **Data browser** — read-only view of the game's data tables from the archives: search
   records by name or key, show fields with values where the layout is verified, raw bytes
   otherwise. *(M)*
3. **Change from the browser** — pick a field (or select bytes) and enter a new value; Pailune adds
   the change with the original bytes filled in (format 2 `entry` + `rel_offset`, or format 3
   `set` where the field is proven). *(M)*
4. **Check against the game** — dry run on the installed version: every change found, original
   bytes match, no overlaps; shown per change in the editor. *(S–M)*
5. **Test loop** — enable, Apply and launch from the editor; after a game update, re-check and
   offer to rebase offsets by record name. *(M)*
6. **Package** — zip with `modinfo`, readme and version for Nexus upload; version bump. *(S)*

### B-17 ASI mod creation (second)

1. **Research and decision record** — language and toolchain (Rust `cdylib` or C++ via MinGW for
   `x86_64-pc-windows-gnu`, built on Linux), the ASI loader contract, logging, what a template
   can offer without knowledge of the game's code. *(Research)*
2. **Templates** — *Create ASI plugin* scaffolds a project (entry point, INI settings, log file)
   outside the game folder. *(M)*
3. **Build and deploy** — build from Pailune, stage the result as a mod, Apply, launch. *(M)*
4. **Debug loop** — show the plugin's log, crash and loader messages in Pailune; rebuild and
   redeploy with one action. *(M)*
5. **Package** — DLL/ASI, INI and readme as an installable mod. *(S)*

## Phase 16 — Pailune Modding SDK (B-18)

A standalone project generator and development kit for creating Crimson Desert mods from scratch:

1. **Project Scaffolding (MCP & GUI)** — create new standalone ASI or JSON mod projects via GUI wizard
   or MCP control protocol (`spawn_mod_project`). Asks for project name, target folder location,
   mod type (ASI or JSON), and a description of its intended behavior. *(M)*
2. **Bundled Libraries & Templates**:
   - For ASI mods: C++ MinGW and Rust `cdylib` project skeletons (`Cargo.toml` / `Makefile`), loader
     hooks, logging harness, and INI configuration parser.
   - For JSON mods: format-3 schemas, target definition templates, and layout reference snippets. *(M)*
3. **Integrated Markdown Documentation** — automatically generated `README.md`, `ARCHITECTURE.md`,
   and table/hook reference docs inside the project folder explaining build instructions and engine
   contracts. *(S)*
4. **Mod Export Pipeline** — single-click/command export bundling the project into a validated,
   staged Pailune mod and packaging a distributable release archive for Crimson Desert on Nexus. *(M)*

## Phase 17 — Pre-Release Refinement & Polish (Completed)

1. **GUI Aesthetic Redesign** — cohesive styling, typography, responsive pane hierarchy, refined
   visual badges with tinted fills and softened corners, `card_frame` panel containers, and WCAG AA accessibility. *(Completed)*
2. **Final Pre-Release Code Refactoring** — clean compiler check with zero warnings, accurate deploy
   summaries for overlay and in-place paths, modernized descriptions, and 100% test pass rate across 176 automated tests. *(Completed)*

## Phase 18 — General Public Release

- B-08 (step 2) Windows and macOS native deployment and packaging (deferred / optional).
- A-21 Register Pailune with Nexus Mods (AUP agreement) for public distribution.
- Release tagging, AppImage and Linux tarball distribution.

## Phase 19 — Visual Mod Creator (No-Code Node Studio)

A node-based, visual mod creation environment embedded inside Pailune for non-technical creators (`docs/design/visual-mod-creator.md`):
1. **Node Graph Engine & IR Compiler** — graph state serialization (`graph.json`), topological evaluation, and compilation into verified Format-3.1 table patches and XML merge descriptors.
2. **Interactive Node Canvas in egui** — pannable/zoomable canvas, color-coded typed sockets, bezier connection curves, and real-time diff preview against game tables.
3. **Template Library & Instant Test Loop** — 1-click starter templates (*Mega Stacks*, *Loot Bounty*, *Crate Rewards*), live `⚡ Apply` & `▶ Launch` loop, and direct Nexus ZIP packaging.

## Owner tasks

- A-21 Register Pailune with Nexus Mods (API acceptable use policy) before a public release.
- Real-world tests: a JSON mod (e.g. MEGA STACKS) and a collection install.
