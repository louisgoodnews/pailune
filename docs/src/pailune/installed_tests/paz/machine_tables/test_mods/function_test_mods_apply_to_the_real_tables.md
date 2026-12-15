# `test_mods_apply_to_the_real_tables`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_tables/test_mods.rs:11`
- **Visibility:** `private`

## Purpose

Applies the test mods to the installed game's tables in memory and checks the resulting values.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
