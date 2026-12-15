# `scan_group`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/pac_storage.rs:26`
- **Visibility:** `private`

## Purpose

Reads one archive group's index and returns the `.pac` entries with their storage kind and size, for the storage check.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
