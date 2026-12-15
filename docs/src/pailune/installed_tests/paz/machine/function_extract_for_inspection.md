# `extract_for_inspection`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine.rs:61`
- **Visibility:** `private`

## Purpose

Extracts the entry named by the `PYLUNE_EXTRACT` environment variable into the directory named by `PYLUNE_OUT`, for inspection. Does nothing when either variable is unset.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
