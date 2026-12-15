//! Intents for mods (selection, flags, order, import, update) and for the portable mod list.

use crate::mod_engine::model::MoveTo;
use std::path::PathBuf;

/// Mod management intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModAction {
    Select(String),
    SetEnabled(String, bool),
    SetAll(bool),
    Move(String, MoveTo),
    Delete(String),
    /// Nexus mods: pick a newer file; others: pick a replacement archive.
    Update(String),
    OpenFolder(String),
    ShowReadme(PathBuf),
    CloseReadme,
    ImportFolder,
    ImportFiles,
    /// Files or folders dropped onto the window.
    ImportPaths(Vec<PathBuf>),
    /// Choose the option folder of a multi-variant mod.
    SetVariant(String, String),
    /// Write a file of an installed mod: settings (`.ini`) or JSON patches
    /// (an absolute path inside staging).
    SaveModFile(PathBuf, String),
    /// Bring a deleted mod back from the trash.
    RestoreDeleted(String),
    /// Delete a trash entry for good.
    PurgeDeleted(String),
    /// Open the wizard to create a new JSON mod in staging.
    CreateModPrompt,
    /// Close the create mod wizard.
    CloseCreateMod,
    /// Create a new JSON mod in staging with metadata.
    CreateMod {
        name: String,
        author: String,
        version: String,
        description: String,
    },
    /// Open the dialog to package a mod for distribution.
    PackageModPrompt(String),
    /// Close the package mod dialog.
    ClosePackageMod,
    /// Package a mod into an installable distribution archive.
    PackageMod(crate::mod_engine::package::PackageMetadata),
    /// Open the wizard to spawn a new mod project via the SDK.
    SpawnProjectPrompt,
    /// Close the spawn project dialog.
    CloseSpawnProject,
    /// Scaffold a new mod project via the SDK.
    SpawnProject(crate::ui::state::SpawnProjectDraft),
    Rescan,
}

/// Portable mod list intents (B-12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModListAction {
    /// Write the current list to a file chosen by the user.
    Export,
    /// Read a list and apply it to the installed mods.
    Import,
    /// Download every missing mod that came from Nexus (Premium).
    DownloadMissing,
    /// Open the Nexus page of the missing mod at this index.
    OpenMissing(usize),
    /// Stop tracking the imported list.
    CloseMissing,
}
