//! MCP tool definitions that change the instance, part one.

use super::{NAME, Tool};

/// The `enable_mods` tool, as offered to MCP clients.
pub(super) const ENABLE_MODS: Tool = Tool {
    name: "enable_mods",
    description: "Enable mods. Nothing reaches the game until apply.",
    params: &[("names", "array", "Mod names")],
    read_only: false,
    destructive: false,
};

/// The `disable_mods` tool, as offered to MCP clients.
pub(super) const DISABLE_MODS: Tool = Tool {
    name: "disable_mods",
    description: "Disable mods. Takes effect in the game after apply.",
    params: &[("names", "array", "Mod names")],
    read_only: false,
    destructive: false,
};

/// The `set_all_mods` tool, as offered to MCP clients.
pub(super) const SET_ALL_MODS: Tool = Tool {
    name: "set_all_mods",
    description: "Enable or disable every mod.",
    params: &[(
        "enabled",
        "boolean",
        "true to enable all, false to disable all",
    )],
    read_only: false,
    destructive: false,
};

/// The `move_mod` tool, as offered to MCP clients.
pub(super) const MOVE_MOD: Tool = Tool {
    name: "move_mod",
    description: "Move a mod to a 1-based load-order position (clamped to the list).",
    params: &[NAME, ("position", "integer", "Target position, 1 = first")],
    read_only: false,
    destructive: false,
};

/// The `set_variant` tool, as offered to MCP clients.
pub(super) const SET_VARIANT: Tool = Tool {
    name: "set_variant",
    description: "Choose the option folder of a mod that ships several variants.",
    params: &[NAME, ("variant", "string", "Option folder name")],
    read_only: false,
    destructive: false,
};

/// The `install_mods` tool, as offered to MCP clients.
pub(super) const INSTALL_MODS: Tool = Tool {
    name: "install_mods",
    description: "Install mods from local archives (.zip/.7z/.rar), folders or loose .asi/.dll/.json files. They are added disabled unless configured otherwise.",
    params: &[("paths", "array", "Absolute paths")],
    read_only: false,
    destructive: false,
};

/// The `delete_mod` tool, as offered to MCP clients.
pub(super) const DELETE_MOD: Tool = Tool {
    name: "delete_mod",
    description: "Delete a mod. It moves to Pailune's trash and can be restored from the window.",
    params: &[NAME],
    read_only: false,
    destructive: false,
};

/// The `apply` tool, as offered to MCP clients.
pub(super) const APPLY: Tool = Tool {
    name: "apply",
    description: "Link the enabled mods into the game in load order. Originals are kept as .bak.",
    params: &[],
    read_only: false,
    destructive: false,
};

/// The `unlink_all` tool, as offered to MCP clients.
pub(super) const UNLINK_ALL: Tool = Tool {
    name: "unlink_all",
    description: "Remove every link from the game folder and restore the original files.",
    params: &[],
    read_only: false,
    destructive: false,
};

/// The `clean_slate` tool, as offered to MCP clients.
pub(super) const CLEAN_SLATE: Tool = Tool {
    name: "clean_slate",
    description: "Put the game back to its original state: unlink, restore metadata, set aside other tools' archive folders, disable every mod. Requires confirm: true.",
    params: &[("confirm", "boolean", "Must be true")],
    read_only: false,
    destructive: true,
};
