//! Tests that stay in the binary because they use bin-only modules (Steam, config, db, jobs,
//! mod_engine). Those that read the locally installed game are ignored (`cargo test -- --ignored`);
//! nothing is written to the game.

mod patch;
mod paz;
