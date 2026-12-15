//! Every user intent the views can emit, grouped by feature. Views return
//! these; [`super::actions`] turns them into state changes and jobs.

mod data;
mod game;
mod mods;
mod pages;

pub use self::data::{CreatorAction, DataBrowserAction};
pub use self::game::{BackupAction, DeployAction};
pub use self::mods::{ModAction, ModListAction};
pub use self::pages::{NexusAction, ProfileAction, SetupAction};

use std::path::PathBuf;

/// Main-area page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Mods,
    /// Save slots, save backups and the save editor.
    Saves,
    /// Read-only game data table browser.
    DataBrowser,
    /// Visual node-based mod creator studio.
    Creator,
    Profiles,
    Nexus,
    Log,
    Settings,
}

/// Destructive actions that need an explicit confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confirm {
    CleanSlate,
    DeleteMod(String),
    DeleteProfile(String),
    UninstallCollection(String),
    RestoreBackup(PathBuf),
    RestoreSaves(PathBuf),
    /// Roll the game back to this in-place version (its files and archive links).
    RollBackInplace(u32),
    /// Write the values typed into the save viewer (`n` changes).
    EditSave(usize),
    /// Replace the Creator graph with the project in this folder, discarding unsaved changes.
    OpenProject(PathBuf),
    /// Deploy the Creator mod; the text lists every change and its check result.
    ApplyCreator(String),
}

/// Every user intent the views can emit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Mod(ModAction),
    Deploy(DeployAction),
    Profile(ProfileAction),
    Nexus(NexusAction),
    Setup(SetupAction),
    Backup(BackupAction),
    Guide(super::guide::GuideAction),
    ModList(ModListAction),
    SwitchTab(Tab),
    BrowseGameDir,
    SaveSettings,
    RefreshLog,
    OpenLogFolder,
    /// Copy the shown log entries to the clipboard.
    CopyLog,
    /// Close Pailune.
    Quit,
    /// Put text on the clipboard.
    Copy(String),
    Notice(super::notify::NoticeAction),
    Ask(Confirm),
    Dismiss,
    DataBrowser(DataBrowserAction),
    Creator(CreatorAction),
}
