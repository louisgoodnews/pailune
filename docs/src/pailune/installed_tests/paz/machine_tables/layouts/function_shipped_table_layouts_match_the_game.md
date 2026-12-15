# `shipped_table_layouts_match_the_game`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_tables/layouts.rs:10`
- **Visibility:** `private`

## Purpose

Checks that the shipped table layouts match the installed game's table files.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
