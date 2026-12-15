//! Intents that act on the game folder, its backups and its save files.

use std::path::PathBuf;

/// Game-directory intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeployAction {
    Apply,
    UnlinkAll,
    CleanSlate,
    RestoreOverlays,
    RefreshBackup,
    /// Roll back to this in-place version (after confirmation).
    RollBackInplace(u32),
    Launch,
    /// Ask Steam to verify the game files (after a game update).
    VerifyGame,
}

/// Backup intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupAction {
    /// Back up settings and the mod list (`full`: with mod files).
    Create {
        full: bool,
    },
    /// Restore a backup (after confirmation).
    Restore(PathBuf),
    /// Pick a backup file elsewhere and restore it (after confirmation).
    RestoreFromFile,
    Delete(PathBuf),
    OpenFolder,
    /// Back up the game's save files now.
    BackUpSaves,
    /// Put a save backup back in place (after confirmation).
    RestoreSaves(PathBuf),
    /// Open the game's save folder.
    OpenSaveFolder,
    /// Show the contents of a save slot (read-only).
    InspectSave(PathBuf),
    CloseSaveView,
    /// Ask before writing the typed values.
    SaveEdits,
    /// Write them (confirmed).
    WriteSaveEdits,
    DiscardSaveEdits,
    /// Queue a list item deletion.
    DeleteListItem {
        list_at: usize,
        index: usize,
        label: String,
    },
    /// Queue a list item duplication.
    DuplicateListItem {
        list_at: usize,
        index: usize,
        label: String,
    },
}
