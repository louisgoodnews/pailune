# `dry_run_a_mod_against_the_game`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/dry_run.rs:11`
- **Visibility:** `private`

## Purpose

Dry run of the mod in the directory named by `PYLUNE_DRY_RUN_MOD`: prints each file's placement and the options found, and builds an overlay into `PYLUNE_DRY_RUN_OUT` from the installed game. Does nothing when either variable is unset.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
