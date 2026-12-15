# `parses_the_installed_archives`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine.rs:16`
- **Visibility:** `private`

## Purpose

Parses the installed game's version, `0.papgt` and every present `0.pamt`, checks each registered checksum, and decrypts and decompresses one real encrypted XML entry.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
