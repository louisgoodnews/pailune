# `encrypted_xml`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_xml.rs:11`
- **Visibility:** `pub`

## Purpose

Finds the first encrypted XML entry under 200 KB in the given groups that decrypts to XML, and returns its group, virtual path and decrypted bytes. The ChaCha20 key depends on the name, so each candidate is tried with an `.xml` suffix.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
