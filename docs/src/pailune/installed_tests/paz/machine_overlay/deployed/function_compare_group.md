# `compare_group`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/deployed.rs:37`
- **Visibility:** `private`

## Purpose

Asserts that one deployed group's file `name` equals the bytes `ours`, and that the vanilla copy differs when the overlay changed it.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
