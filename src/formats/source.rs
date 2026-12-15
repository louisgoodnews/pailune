//! The game's tables as the patch checks see them. `patch` reaches the tables
//! only through this trait, and `tables` implements it, so neither depends on
//! the other.

use super::change::Change;
use super::intent::Intent;
use crate::error::Result;
use std::path::Path;

/// Access to the game's data tables, used to check a JSON mod against the
/// installed game.
pub trait TableSource {
    /// Reads a table's header and body from archive group 0008. `stem` is the
    /// table's file name without its extension.
    fn read_table_raw(&self, game_dir: &Path, stem: &str) -> Result<(Vec<u8>, Vec<u8>)>;

    /// Resolves format-3 intents against one table. Returns the changes they
    /// make, and the messages for the intents that cannot be resolved.
    fn resolve(
        &self,
        table_file: &str,
        header: &[u8],
        body: &[u8],
        intents: &[Intent],
    ) -> (Vec<Change>, Vec<String>);
}
