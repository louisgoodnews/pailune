# `vanilla_pac_storage`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/pac_storage.rs:12`
- **Visibility:** `private`

## Purpose

Checks how the installed game stores `.pac` meshes across the archive groups, using the `scan_group` and `decode_sample` helpers.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
