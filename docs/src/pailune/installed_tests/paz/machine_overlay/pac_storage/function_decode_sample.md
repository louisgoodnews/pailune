# `decode_sample`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_overlay/pac_storage.rs:54`
- **Visibility:** `private`

## Purpose

Extracts one stored `.pac` sample from a group and checks that it decodes to the expected uncompressed mesh.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
