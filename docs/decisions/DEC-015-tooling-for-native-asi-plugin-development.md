# DEC-015: Tooling for native ASI plugin development (accepted 2026-10-28)

- **Status:** accepted
- **Formerly:** D-15 in `docs/decisions.md` (same number; code and docs may still cite D-15)

**Context.** B-17 asks for native ASI mod creation tooling. Game mechanics not controlled by data tables are hardcoded into the executable. Authors hook these functions via ASI proxy DLL loaders (`winmm.dll`, etc.). Developing plugins on Linux for Windows x64 requires cross-compilation toolchains, loader synchronization discipline, and log visibility.
**Decision.** Pailune provides complete native mod creation tooling: project scaffolding (Rust `cdylib` and C++ MinGW with static CRT linking and pattern scanning harnesses), background build runners targeting `x86_64-pc-windows-gnu`, staging directly to `bin64/`, one-click deploy/apply, live log monitoring from `bin64/<name>.log`, and release packaging. Pailune remains strictly a tool harness: it never analyzes, disassembles, or modifies protected executable code.
