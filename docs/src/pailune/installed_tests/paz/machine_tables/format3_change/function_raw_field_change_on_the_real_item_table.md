# `raw_field_change_on_the_real_item_table`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_tables/format3_change.rs:10`
- **Visibility:** `private`

## Purpose

Changes one raw field of the installed item table in memory and checks that the table format-3 reader reports exactly that change.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune paz -- --ignored --test-threads=1`. Nothing is written to the game.
