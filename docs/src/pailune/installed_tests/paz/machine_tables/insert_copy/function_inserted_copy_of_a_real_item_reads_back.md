# `inserted_copy_of_a_real_item_reads_back`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/paz/machine_tables/insert_copy.rs:14`
- **Visibility:** `private`

## Purpose

Copies the real `Pyeonjeon_Arrow` record of the installed item table under a new key and name, inserts it in memory, and checks that the table still reads back with the new record last and every other record unchanged.

## Notes

Test-only. It reads the locally installed game, so it is `#[ignore]` and runs with `cargo test --all-features --bin pailune installed -- --ignored --test-threads=1`. Nothing is written to the game. It verifies the in-memory insert only; whether the game accepts inserted records is still unverified (GAP-001).
