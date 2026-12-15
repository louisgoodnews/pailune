# DEC-006: egui for the interface

- **Status:** accepted
- **Formerly:** D-06 in `docs/decisions.md` (same number; code and docs may still cite D-06)

**Decision.** Immediate-mode egui/eframe.
**Why.** One native binary without a web runtime, fast to build and test (the whole app runs
headless in tests, and screens can be rendered offscreen), and simple state handling: views are
functions of `PailuneApp` that return intents.
**Trade-off.** Fewer native widgets; accessibility relies on egui's AccessKit support. The emoji
font is bundled so icons do not depend on system fonts.
