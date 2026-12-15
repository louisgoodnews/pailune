---
id: BUG-029
type: bug
title: "Packaging: no LICENSE, CHANGELOG, CI, window icon, launcher .desktop, release profile,…"
status: fixed
resolution: fixed
severity: trivial
priority: low
story: null
task: null
milestone: MS-001
blocked_by: []
blocks: []
relates_to: [EPIC-007]
duplicate_of: null
references: [docs/audit.md#a-29]
commits: []
pull_requests: []
labels: [legacy-import, audit]
created: 2026-10-25
updated: 2026-12-15
---

# BUG-029: Packaging: no LICENSE, CHANGELOG, CI, window icon, launcher .desktop, release profile,…

## Summary

Packaging: no LICENSE, CHANGELOG, CI, window icon, launcher `.desktop`, release profile, AppImage/Flatpak.

## Acceptance criteria

- [x] See the finding; the fix is in the audit.

## Resolution

Delivered, recorded in docs/board.md: A-29 AppImage: `packaging/appimage.sh` assembles an AppDir (binary, desktop entry, SVG and 256 px icons, AppStream metadata) and packs it with `appimagetool`; CI builds it on Ubuntu 22.04 for tags `v*` (glibc ≥ 2.35; a local CachyOS build needs glibc 2.44) wit | A-29 (part) dual license MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

## Notes

Legacy ID A-29 from docs/audit.md. Epic: EPIC-007.
