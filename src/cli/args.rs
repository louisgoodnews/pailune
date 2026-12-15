//! Command-line arguments: the top-level parser type, the command enums and their parse entry point.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Pailune — Crimson Desert mod manager.
#[derive(Debug, Parser)]
#[command(name = "pailune", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub(super) command: Option<Command>,
    /// Print machine-readable JSON.
    #[arg(long, global = true)]
    pub(super) json: bool,
    /// Confirm an operation that cannot be undone (clean-slate, restore, doctor --repair).
    #[arg(long, global = true)]
    pub(super) yes: bool,
}

/// Commands; each maps to one [`Op`].
#[derive(Debug, Subcommand)]
pub(super) enum Command {
    /// Game, deployment and mod counts.
    Status,
    /// Mods in load order.
    List,
    /// Saved profiles.
    Profiles,
    /// Recent events (installs, deployments, errors).
    Log {
        /// Only events of this mod.
        #[arg(long = "mod")]
        mod_name: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Pailune and save-game backups.
    Backups,
    /// Health check: orphan links, stale .bak files, 0.papgt. Read-only; `--repair` plans the
    /// repairs, and `--repair --yes` applies them.
    Doctor {
        #[arg(long)]
        repair: bool,
    },
    /// The game's save slots (level, time).
    Saves,
    /// Which shipped table layouts still match the installed game (read-only).
    LayoutReport,
    /// Everything a save slot contains, read-only (`--find` filters).
    Save {
        /// Slot name or number, e.g. `slot1` or `1`.
        slot: String,
        #[arg(long)]
        find: Option<String>,
    },
    /// Enable mods (nothing reaches the game until `apply`).
    Enable {
        names: Vec<String>,
        #[arg(long)]
        all: bool,
    },
    /// Disable mods.
    Disable {
        names: Vec<String>,
        #[arg(long)]
        all: bool,
    },
    /// Move a mod to a load-order number (1 = first; last wins conflicts).
    Move { name: String, position: usize },
    /// Choose the option folder of a mod with variants.
    Variant { name: String, variant: String },
    /// Install mods from archives, folders or loose files.
    Install { paths: Vec<PathBuf> },
    /// Delete a mod (it stays restorable in the window's "Recently deleted").
    Delete { name: String },
    /// Link the enabled mods into the game.
    Apply,
    /// Remove every link and restore the original files.
    Unlink,
    /// Put the game back to its original state and disable every mod (needs --yes).
    CleanSlate,
    /// Save or load a profile.
    Profile {
        #[command(subcommand)]
        action: ProfileCommand,
    },
    /// Write the mod list to a file.
    Export { path: PathBuf },
    /// Apply a mod list file; missing mods are reported.
    Import { path: PathBuf },
    /// Back up settings and the mod list (--full: with mod files).
    Backup {
        #[arg(long)]
        full: bool,
    },
    /// Restore a Pailune backup (needs --yes).
    Restore { path: PathBuf },
    /// Back up the game's save files.
    BackupSaves,
    /// Check Nexus Mods for updates.
    CheckUpdates,
    /// Start the game (applies pending changes first if configured).
    Launch,
    /// Build an ASI or native mod project and optionally stage it (SDK).
    BuildProject {
        /// Project directory containing Cargo.toml or Makefile.
        path: PathBuf,
        /// Compile in release mode.
        #[arg(long, default_value_t = true)]
        release: bool,
        /// Stage into Pailune staging directory after build.
        #[arg(long, default_value_t = true)]
        stage: bool,
    },
    /// Read recent log output from an ASI plugin in the game directory.
    PluginLog {
        /// Plugin name (without .asi or .log).
        name: String,
        /// Maximum number of lines.
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Serve these operations over the Model Context Protocol (stdio).
    Mcp,
}

/// Profile subcommands.
#[derive(Debug, Subcommand)]
pub(super) enum ProfileCommand {
    Save { name: String },
    Load { name: String },
}

/// Parses the arguments; `None` means "open the window": no arguments, or
/// only `nxm://` links from the browser (checked before clap sees them).
pub fn parse() -> Option<Cli> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().all(|a| a.starts_with("nxm://")) {
        true => None,
        false => Some(Cli::parse()),
    }
}
