# Decisions

A log of every decision made while working on this project. One decision per file.

## What goes here

Every decision that changes what the project does, how it is built, or how the work is run.
Examples: choosing a dependency, choosing a data layout, changing a status or a limit, settling
a question a research agent analysed.

A decision that changes the architecture ALSO gets an ADR in [docs/adr/](../adr/). The decision
file links to the ADR, and the ADR links back.

## Naming

Files are named `DEC-<NNN>-<kebab-case-title>.md`, numbered from `001`. Numbers are never reused.
A superseded decision keeps its file, with `status: superseded` and a link to its replacement.
Earlier decisions D-01 … D-16 keep their numbers as DEC-001 … DEC-016.

## Format

Copy [docs/templates/decision.md](../templates/decision.md) and fill it in. The decision record
must say which research, if any, led to it, so the reasoning can be found later.

## Index

| Decision | Title | Status |
|---|---|---|
| [DEC-001](DEC-001-symlinks-instead-of-copies.md) | Symlinks instead of copies | accepted |
| [DEC-002](DEC-002-write-ahead-link-journal-in-sqlite.md) | Write-ahead link journal in SQLite | accepted |
| [DEC-003](DEC-003-own-archive-group-instead-of-editing-the-game-s-archives.md) | Own archive group instead of editing the game's archives | accepted |
| [DEC-004](DEC-004-sqlite-for-state-toml-for-settings.md) | SQLite for state, TOML for settings | accepted |
| [DEC-005](DEC-005-one-exclusive-lane-for-game-folder-jobs.md) | One exclusive lane for game-folder jobs | accepted |
| [DEC-006](DEC-006-egui-for-the-interface.md) | egui for the interface | accepted |
| [DEC-007](DEC-007-undo-instead-of-confirmations.md) | Undo instead of confirmations | accepted |
| [DEC-008](DEC-008-network-only-on-request.md) | Network only on request | accepted |
| [DEC-009](DEC-009-save-game-backups-before-every-launch.md) | Save-game backups before every launch | accepted |
| [DEC-010](DEC-010-dual-license-mit-or-apache-2-0.md) | Dual license MIT OR Apache-2.0 | accepted |
| [DEC-011](DEC-011-deployment-per-platform.md) | Deployment per platform | accepted |
| [DEC-012](DEC-012-no-script-runtime-in-pailune.md) | No script runtime in Pailune | accepted |
| [DEC-013](DEC-013-pailune-also-creates-mods.md) | Pailune also creates mods | accepted |
| [DEC-014](DEC-014-mods-may-be-written-into-the-game-s-archives-with-backups.md) | Mods may be written into the game's archives, with backups | accepted |
| [DEC-015](DEC-015-tooling-for-native-asi-plugin-development.md) | Tooling for native ASI plugin development | accepted |
| [DEC-016](DEC-016-visual-node-based-mod-creator.md) | Visual node-based mod creator | accepted |
| [DEC-017](DEC-017-adopt-agentic-starter-template.md) | Adopt the agentic-starter-for-rust template, with recorded deviations | accepted |
| [DEC-018](DEC-018-shared-build-and-baseline-mapping-for-story-019.md) | Shared build directory and baseline mapping for the STORY-019 deployment | accepted |
| [DEC-019](DEC-019-keep-overlay-question-open.md) | Keep the data-table overlay question open until an in-game repeat | accepted |
| [DEC-020](DEC-020-conditional-nexus-write-actions.md) | Allow Nexus endorse and track only under conditions | accepted |
| [DEC-021](DEC-021-additive-requires-in-modinfo.md) | Add an optional requires list to modinfo.json, warn only | accepted |
| [DEC-022](DEC-022-next-table-families.md) | Order the next creator table families | accepted |
| [DEC-023](DEC-023-keep-windows-macos-and-deck-deferred.md) | Keep Windows, macOS and Steam Deck deferred | accepted |
| [DEC-024](DEC-024-shared-build-target-for-epic-deployment.md) | Shared build target for the EPIC-003 and EPIC-004 deployment | accepted |
| [DEC-025](DEC-025-close-epic-004-nexus-integration.md) | Close EPIC-004, Nexus Mods integration | accepted |

The rules are in [documentation.md](../rules/documentation.md#decisions). The process is in
[docs/agents/CONTRACT.md](../agents/CONTRACT.md).
