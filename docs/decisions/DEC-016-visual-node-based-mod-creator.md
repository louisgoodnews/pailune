# DEC-016: Visual Node-Based Mod Creator (accepted 2026-10-28)

- **Status:** accepted
- **Formerly:** D-16 in `docs/decisions.md` (same number; code and docs may still cite D-16)

**Context.** Format-3 semantic patching (`.field.json`) enables high-level gameplay customization (stack sizes, drop rates, rewards) without calculating raw byte offsets. However, hand-authoring JSON requires knowing internal schemas, field types, and hex IDs. Non-technical users require a visual, no-code authoring workflow to create mods safely.
**Decision.** Embed a node graph editor directly into Pailune (`Tab::Creator`) built with immediate-mode egui. Graphs are constructed with typed sockets (`ItemRef`, `DropTableRef`, `Number`, `Boolean`, `Text`), validated via topological sorting with cycle detection, and compiled deterministically into Format-3 table patches (`iteminfo.pabgb`, `dropsetinfo.pabgb`, `wantedinfo.pabgb`). Projects persist graph state (`graph.json`) alongside `modinfo.json` in the mod's staging folder so projects remain visually editable, exportable to distributable ZIPs, and deployable with one click.
