# `strict_index_checks_of_vanilla_and_overlay`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_validate.rs:10`
- **Visibility:** `private`

## Purpose

Checks every installed index strictly, with the `pamt_check` rules, and the deployed overlay's indexes. Read only.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
