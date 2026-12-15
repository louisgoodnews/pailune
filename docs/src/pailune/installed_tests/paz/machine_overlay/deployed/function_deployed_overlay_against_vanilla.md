# `deployed_overlay_against_vanilla`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/deployed.rs:11`
- **Visibility:** `private`

## Purpose

Compares the overlay Pailune deployed into the game with the vanilla archives, group by group.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
