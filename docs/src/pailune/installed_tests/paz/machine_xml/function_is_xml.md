# `is_xml`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_xml.rs:36`
- **Visibility:** `private`

## Purpose

True when the bytes are valid UTF-8 that opens with a tag (`<name`, `<?` or `<!`). A wrong key can produce binary that starts with `<` by chance, so the first byte alone is not enough.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
