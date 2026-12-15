//! MCP tool definitions that change the instance, part two.

use super::{NAME, Tool};

/// The `save_profile` tool, as offered to MCP clients.
pub(super) const SAVE_PROFILE: Tool = Tool {
    name: "save_profile",
    description: "Save the current enabled mods and order as a profile.",
    params: &[NAME],
    read_only: false,
    destructive: false,
};

/// The `load_profile` tool, as offered to MCP clients.
pub(super) const LOAD_PROFILE: Tool = Tool {
    name: "load_profile",
    description: "Switch to a saved profile (call apply afterwards).",
    params: &[NAME],
    read_only: false,
    destructive: false,
};

/// The `export_mod_list` tool, as offered to MCP clients.
pub(super) const EXPORT_MOD_LIST: Tool = Tool {
    name: "export_mod_list",
    description: "Write the whole setup (order, flags, options, Nexus origins) to a JSON file.",
    params: &[("path", "string", "Absolute target path")],
    read_only: false,
    destructive: false,
};

/// The `import_mod_list` tool, as offered to MCP clients.
pub(super) const IMPORT_MOD_LIST: Tool = Tool {
    name: "import_mod_list",
    description: "Apply a mod list file to the installed mods; reports mods that are not installed.",
    params: &[("path", "string", "Absolute path of the list")],
    read_only: false,
    destructive: false,
};

/// The `create_backup` tool, as offered to MCP clients.
pub(super) const CREATE_BACKUP: Tool = Tool {
    name: "create_backup",
    description: "Back up settings, mod list and profiles (full: also every mod file).",
    params: &[("full", "boolean", "Optional: include mod files")],
    read_only: false,
    destructive: false,
};

/// The `restore_backup` tool, as offered to MCP clients.
pub(super) const RESTORE_BACKUP: Tool = Tool {
    name: "restore_backup",
    description: "Restore a Pailune backup (all mods must be unlinked; a safety backup is taken first). Requires confirm: true.",
    params: &[
        ("path", "string", "Backup file from list_backups"),
        ("confirm", "boolean", "Must be true"),
    ],
    read_only: false,
    destructive: true,
};

/// The `backup_saves` tool, as offered to MCP clients.
pub(super) const BACKUP_SAVES: Tool = Tool {
    name: "backup_saves",
    description: "Back up the game's save files.",
    params: &[],
    read_only: false,
    destructive: false,
};

/// The `check_updates` tool, as offered to MCP clients.
pub(super) const CHECK_UPDATES: Tool = Tool {
    name: "check_updates",
    description: "Check Nexus Mods for newer files of installed mods (needs a stored API key).",
    params: &[],
    read_only: false,
    destructive: false,
};

/// The `launch_game` tool, as offered to MCP clients.
pub(super) const LAUNCH_GAME: Tool = Tool {
    name: "launch_game",
    description: "Start Crimson Desert through Steam (pending changes are applied first if configured; saves are backed up).",
    params: &[],
    read_only: false,
    destructive: false,
};

/// The `build_mod_project` tool, as offered to MCP clients.
pub(super) const BUILD_MOD_PROJECT: Tool = Tool {
    name: "build_mod_project",
    description: "Compile an ASI or native mod project and optionally stage it into Pailune (Pailune Modding SDK).",
    params: &[
        (
            "project_path",
            "string",
            "Absolute path to the project directory containing Cargo.toml or Makefile",
        ),
        (
            "release",
            "boolean",
            "Optional: compile in release mode (default: true)",
        ),
        (
            "stage",
            "boolean",
            "Optional: install directly into Pailune staging (default: true)",
        ),
    ],
    read_only: false,
    destructive: false,
};
