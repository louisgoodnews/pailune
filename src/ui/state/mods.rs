//! Mods page state: selection, dialogs for new, packaged and spawned mods, and the trash.

use crate::mod_engine::conflicts::ConflictReport;
use crate::mod_engine::model::ModDetails;
use std::path::PathBuf;

/// Mods page state.
#[derive(Debug, Clone, Default)]
pub struct ModsState {
    pub selected: Option<String>,
    /// Details of the selected mod (name, details).
    pub details: Option<(String, ModDetails)>,
    /// Open readme (path, text).
    pub readme: Option<(PathBuf, String)>,
    pub conflicts: ConflictReport,
    /// Generation of the newest requested analysis.
    pub conflict_generation: u64,
    /// The mod list changed while an analysis was in flight; run again after it.
    pub conflicts_rerun: bool,
    /// Text filter of the mod list (case-insensitive name match).
    pub filter: String,
    /// Deleted mods in the trash, newest first.
    pub trash: Vec<crate::mod_engine::trash::TrashItem>,
    /// Trash id of the mod deleted last, offered as "Undo".
    pub undo: Option<String>,
    /// An imported mod list whose missing mods are still being installed;
    /// re-applied after each finished download.
    pub list_import: Option<ListImport>,
    /// Dialog state when creating a new JSON mod.
    pub create_mod: Option<CreateModDraft>,
    /// Dialog state when packaging a mod for distribution.
    pub package_mod: Option<crate::mod_engine::package::PackageMetadata>,
    /// Dialog state when spawning a new mod project via the SDK.
    pub spawn_project: Option<SpawnProjectDraft>,
}

/// Draft state for spawning a new mod project via the SDK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnProjectDraft {
    pub name: String,
    pub mod_type: crate::sdk::ProjectType,
    pub location: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub stage_after: bool,
}

impl Default for SpawnProjectDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            mod_type: crate::sdk::ProjectType::Asi,
            location: String::new(),
            author: String::new(),
            version: "1.0".into(),
            description: String::new(),
            stage_after: true,
        }
    }
}

/// Draft fields for creating a new JSON mod in staging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateModDraft {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
}

impl Default for CreateModDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            author: String::new(),
            version: "1.0".into(),
            description: String::new(),
        }
    }
}

/// An imported mod list and the mods it names that are not installed.
#[derive(Debug, Clone)]
pub struct ListImport {
    pub list: crate::modlist::ModList,
    pub missing: Vec<crate::modlist::ListedMod>,
}
