# `export_tables_for_layout_research`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_tables/export.rs:11`
- **Visibility:** `private`

## Purpose

Writes the installed game's data tables to a directory for layout research, when the output directory is given. Read only for the game; nothing is written to it.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
