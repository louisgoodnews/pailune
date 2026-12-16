# `reads_the_item_table`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/patch/machine.rs:10`
- **Visibility:** `private`

## Purpose

Reads the installed game's `iteminfo` table through the table reader and checks its key size and record count against the installed build.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune patch -- --ignored --test-threads=1`. Nothing is written to the game.
