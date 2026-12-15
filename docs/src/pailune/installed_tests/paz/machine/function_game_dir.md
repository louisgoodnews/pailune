# `game_dir`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine.rs:9`
- **Visibility:** `private`

## Purpose

Returns the installed game's directory, found in the Steam libraries. Panics when the game is not installed, which is why the test is ignored by default.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
