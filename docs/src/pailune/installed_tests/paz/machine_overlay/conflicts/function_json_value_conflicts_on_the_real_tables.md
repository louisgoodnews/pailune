# `json_value_conflicts_on_the_real_tables`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/conflicts.rs:10`
- **Visibility:** `private`

## Purpose

Runs the JSON value-conflict detection against the installed game's tables and checks the reported overlaps.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
