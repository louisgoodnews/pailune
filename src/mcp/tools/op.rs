//! Maps a tool call to the operation it runs and returns the result.

use crate::cli::ops::Op;
use serde_json::Value;
use std::path::PathBuf;

/// Builds the operation for a tool call; `Err` explains bad arguments.
pub fn op(name: &str, args: &Value) -> Result<Op, String> {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(format!("missing string argument '{key}'"))
    };
    let list = |key: &str| {
        args.get(key)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .ok_or(format!("missing array argument '{key}'"))
    };
    let flag = |key: &str| args.get(key).and_then(Value::as_bool).unwrap_or(false);
    let number = |key: &str| args.get(key).and_then(Value::as_u64).map(|n| n as usize);
    let confirmed = |op: Op| match flag("confirm") {
        true => Ok(op),
        false => Err("this cannot be undone: call again with confirm: true".to_string()),
    };
    match name {
        "status" => Ok(Op::Status),
        "list_mods" => Ok(Op::List),
        "list_profiles" => Ok(Op::Profiles),
        "read_log" => Ok(Op::Log {
            mod_name: text("mod_name").ok(),
            limit: number("limit").unwrap_or(50),
        }),
        "list_backups" => Ok(Op::Backups),
        "list_saves" => Ok(Op::Saves),
        "layout_report" => Ok(Op::LayoutReport),
        "read_save" => Ok(Op::SaveShow {
            slot: text("slot")?,
            find: text("find").ok(),
        }),
        "enable_mods" => Ok(Op::SetEnabled {
            names: list("names")?,
            enabled: true,
        }),
        "disable_mods" => Ok(Op::SetEnabled {
            names: list("names")?,
            enabled: false,
        }),
        "set_all_mods" => Ok(Op::SetAll(flag("enabled"))),
        "move_mod" => Ok(Op::Move {
            name: text("name")?,
            position: number("position").ok_or("missing integer argument 'position'")?,
        }),
        "set_variant" => Ok(Op::SetVariant {
            name: text("name")?,
            variant: text("variant")?,
        }),
        "install_mods" => Ok(Op::Install {
            paths: list("paths")?.into_iter().map(PathBuf::from).collect(),
        }),
        "delete_mod" => Ok(Op::Delete {
            name: text("name")?,
        }),
        "apply" => Ok(Op::Apply),
        "unlink_all" => Ok(Op::Unlink),
        "clean_slate" => confirmed(Op::CleanSlate),
        "save_profile" => Ok(Op::ProfileSave {
            name: text("name")?,
        }),
        "load_profile" => Ok(Op::ProfileLoad {
            name: text("name")?,
        }),
        "export_mod_list" => Ok(Op::ExportList {
            path: text("path")?.into(),
        }),
        "import_mod_list" => Ok(Op::ImportList {
            path: text("path")?.into(),
        }),
        "create_backup" => Ok(Op::Backup { full: flag("full") }),
        "restore_backup" => confirmed(Op::RestoreBackup {
            path: text("path")?.into(),
        }),
        "backup_saves" => Ok(Op::BackupSaves),
        "check_updates" => Ok(Op::CheckUpdates),
        "launch_game" => Ok(Op::Launch),
        "spawn_mod_project" => Ok(Op::SpawnProject {
            name: text("name")?,
            location: PathBuf::from(text("location")?),
            mod_type: text("mod_type")?,
            author: text("author").ok(),
            version: text("version").ok(),
            description: text("description").ok(),
        }),
        "export_mod_project" => Ok(Op::ExportProject {
            project_path: PathBuf::from(text("project_path")?),
            output_path: text("output_path").ok().map(PathBuf::from),
            stage: flag("stage"),
        }),
        "build_mod_project" => Ok(Op::BuildProject {
            project_path: PathBuf::from(text("project_path")?),
            release: args.get("release").and_then(Value::as_bool).unwrap_or(true),
            stage: args.get("stage").and_then(Value::as_bool).unwrap_or(true),
        }),
        "read_plugin_log" => Ok(Op::ReadPluginLog {
            name: text("name")?,
            limit: number("limit").unwrap_or(100),
        }),
        other => Err(format!("unknown tool '{other}'")),
    }
}
