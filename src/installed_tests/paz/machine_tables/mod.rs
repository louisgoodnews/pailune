//! Read-only checks of the data tables against the locally installed game
//! (`cargo test -- --ignored`). Each check is in its own file. Nothing is
//! written to the game.

mod export;
mod format3_change;
mod insert_copy;
mod layouts;
mod test_mods;

/// The installed game, found in the Steam libraries.
fn game_dir() -> std::path::PathBuf {
    crate::steam::library::find_game(crate::config::CRIMSON_DESERT_APP_ID).expect("game installed")
}
