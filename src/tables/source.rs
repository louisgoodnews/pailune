//! The game's data tables, reached by the patch checks through
//! [`TableSource`](crate::formats::source::TableSource).

use super::{browser, format3};
use crate::error::Result;
use crate::formats::change::Change;
use crate::formats::intent::Intent;
use crate::formats::source::TableSource;
use std::path::Path;

/// The game's data tables, read from its archives and resolved by the format-3 rules.
pub struct GameTables;

impl TableSource for GameTables {
    fn read_table_raw(&self, game_dir: &Path, stem: &str) -> Result<(Vec<u8>, Vec<u8>)> {
        browser::read_table_raw(game_dir, stem)
    }

    fn resolve(
        &self,
        table_file: &str,
        header: &[u8],
        body: &[u8],
        intents: &[Intent],
    ) -> (Vec<Change>, Vec<String>) {
        format3::resolve(table_file, header, body, intents)
    }
}
