# DEC-012: No script runtime in Pailune (accepted 2026-10-26)

- **Status:** accepted
- **Formerly:** D-12 in `docs/decisions.md` (same number; code and docs may still cite D-12)

**Context.** B-13 asked whether scripts can be injected into the running game. The archives
contain no script files; native mods hook functions by pattern scanning via ASI plugins and
break with patches ([research/script-bridge.md](research/script-bridge.md)).
**Decision.** Pailune does not embed a script runtime; it manages ASI loader and plugins well
(install, status, update warnings, INI settings) and extends data patching instead.
