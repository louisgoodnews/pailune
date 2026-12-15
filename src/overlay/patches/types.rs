//! The patch and note types the overlay reads from each mod.

use crate::error::Result;
use crate::patch::JsonMod;
use std::path::PathBuf;

/// A JSON mod file read from staging (or why it could not be read).
pub struct ModPatch {
    pub mod_name: String,
    pub file: PathBuf,
    pub parsed: Result<JsonMod>,
}

/// One line of the patch report, attributed to a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchNote {
    pub mod_name: String,
    pub ok: bool,
    pub message: String,
}
