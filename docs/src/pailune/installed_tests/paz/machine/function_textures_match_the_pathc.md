# `textures_match_the_pathc`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine.rs:86`
- **Visibility:** `private`

## Purpose

Samples installed DDS textures and checks that each template and chunk-size stamp matches the `0.pathc` record, and that raw-chunk textures re-encode byte for byte.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
