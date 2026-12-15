//! The MCP tools Pailune offers (data only).

/// One tool: name, description, input schema, and hints for clients.
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON schema properties (all listed ones are required unless noted).
    pub params: &'static [(&'static str, &'static str, &'static str)],
    pub read_only: bool,
    pub destructive: bool,
}

/// `(name, JSON type, description)` shorthand.
const NAME: (&str, &str, &str) = ("name", "string", "Mod name as shown by list_mods");

/// Every tool, read-only ones first.
mod layout;
mod read;
mod write_a;
mod write_b;

/// Every tool, read-only ones first.
pub const TOOLS: &[Tool] = &[
    read::STATUS,
    read::LIST_MODS,
    read::LIST_PROFILES,
    read::READ_LOG,
    read::LIST_BACKUPS,
    read::LIST_SAVES,
    read::READ_SAVE,
    read::SPAWN_MOD_PROJECT,
    read::EXPORT_MOD_PROJECT,
    read::READ_PLUGIN_LOG,
    layout::LAYOUT_REPORT,
    write_a::ENABLE_MODS,
    write_a::DISABLE_MODS,
    write_a::SET_ALL_MODS,
    write_a::MOVE_MOD,
    write_a::SET_VARIANT,
    write_a::INSTALL_MODS,
    write_a::DELETE_MOD,
    write_a::APPLY,
    write_a::UNLINK_ALL,
    write_a::CLEAN_SLATE,
    write_b::SAVE_PROFILE,
    write_b::LOAD_PROFILE,
    write_b::EXPORT_MOD_LIST,
    write_b::IMPORT_MOD_LIST,
    write_b::CREATE_BACKUP,
    write_b::RESTORE_BACKUP,
    write_b::BACKUP_SAVES,
    write_b::CHECK_UPDATES,
    write_b::LAUNCH_GAME,
    write_b::BUILD_MOD_PROJECT,
];
