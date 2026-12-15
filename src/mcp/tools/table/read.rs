//! Read-only MCP tool definitions: they inspect the instance and change nothing.

use super::{NAME, Tool};

/// The `status` tool, as offered to MCP clients.
pub(super) const STATUS: Tool = Tool {
    name: "status",
    description: "Game folder, number of mods, enabled mods, deployed links, whether changes are pending, active profile.",
    params: &[],
    read_only: true,
    destructive: false,
};

/// The `list_mods` tool, as offered to MCP clients.
pub(super) const LIST_MODS: Tool = Tool {
    name: "list_mods",
    description: "Installed mods in load order (position 1 loads first; later mods win file conflicts), with enabled flag, kind, variant and Nexus origin.",
    params: &[],
    read_only: true,
    destructive: false,
};

/// The `list_profiles` tool, as offered to MCP clients.
pub(super) const LIST_PROFILES: Tool = Tool {
    name: "list_profiles",
    description: "Saved profiles (sets of enabled mods and order) and the active one.",
    params: &[],
    read_only: true,
    destructive: false,
};

/// The `read_log` tool, as offered to MCP clients.
pub(super) const READ_LOG: Tool = Tool {
    name: "read_log",
    description: "Recent journal events (installs, deployments, warnings, errors), newest first.",
    params: &[
        ("mod_name", "string", "Optional: only this mod"),
        (
            "limit",
            "integer",
            "Optional: number of events (default 50)",
        ),
    ],
    read_only: true,
    destructive: false,
};

/// The `list_backups` tool, as offered to MCP clients.
pub(super) const LIST_BACKUPS: Tool = Tool {
    name: "list_backups",
    description: "Pailune backups (settings, mod list, optionally mod files) and save-game backups.",
    params: &[],
    read_only: true,
    destructive: false,
};

/// The `list_saves` tool, as offered to MCP clients.
pub(super) const LIST_SAVES: Tool = Tool {
    name: "list_saves",
    description: "The game's save slots with character level, save time and mission key (read-only).",
    params: &[],
    read_only: true,
    destructive: false,
};

/// The `read_save` tool, as offered to MCP clients.
pub(super) const READ_SAVE: Tool = Tool {
    name: "read_save",
    description: "Everything one save slot contains (character, inventory, quests, knowledge, …) as a tree, read-only. Use `find` to keep only matching branches; full saves are large.",
    params: &[
        ("slot", "string", "Slot name or number, e.g. slot1 or 1"),
        (
            "find",
            "string",
            "Optional: text to search for, e.g. _level or ItemSaveData",
        ),
    ],
    read_only: true,
    destructive: false,
};

/// The `spawn_mod_project` tool, as offered to MCP clients.
pub(super) const SPAWN_MOD_PROJECT: Tool = Tool {
    name: "spawn_mod_project",
    description: "Scaffold a new standalone ASI or JSON mod project with build templates and documentation (Pailune Modding SDK).",
    params: &[
        ("name", "string", "Project name"),
        ("location", "string", "Destination folder location"),
        (
            "mod_type",
            "string",
            "Mod project type: 'asi' (Rust/C++) or 'json' (Format 3)",
        ),
        ("author", "string", "Optional: author name"),
        (
            "version",
            "string",
            "Optional: initial version (default 1.0)",
        ),
        ("description", "string", "Optional: what the mod does"),
    ],
    read_only: true,
    destructive: false,
};

/// The `export_mod_project` tool, as offered to MCP clients.
pub(super) const EXPORT_MOD_PROJECT: Tool = Tool {
    name: "export_mod_project",
    description: "Package a mod project into an installable Crimson Desert distribution archive (Pailune Modding SDK).",
    params: &[
        (
            "project_path",
            "string",
            "Absolute path to the project directory",
        ),
        (
            "output_path",
            "string",
            "Optional: destination export folder",
        ),
        (
            "stage",
            "boolean",
            "Optional: install directly into Pailune staging",
        ),
    ],
    read_only: true,
    destructive: false,
};

/// The `read_plugin_log` tool, as offered to MCP clients.
pub(super) const READ_PLUGIN_LOG: Tool = Tool {
    name: "read_plugin_log",
    description: "Read recent log output from an ASI plugin in the game directory (Pailune Modding SDK).",
    params: &[
        ("name", "string", "Plugin name (without .asi or .log)"),
        (
            "limit",
            "integer",
            "Optional: maximum lines to read (default: 100)",
        ),
    ],
    read_only: true,
    destructive: false,
};
