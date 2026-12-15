//! Runs the read-only command: gathers the report for the requested view.

use super::super::ops::{Op, Report};
use super::backups;
use super::health::{health, repair_plan};
use super::layouts;
use super::list;
use super::log;
use super::profiles;
use super::status;
use crate::config::Config;
use crate::config::paths::DataPaths;
use crate::db;
use crate::error::Result;

/// Runs a read-only operation.
pub fn run(op: &Op, paths: &DataPaths, config: &Config) -> Result<Report> {
    let conn = db::open(&paths.database)?;
    match op {
        Op::Status => status(&conn, config),
        Op::List => list(&conn),
        Op::Profiles => profiles(&conn),
        Op::Doctor => health(&conn, config),
        Op::DoctorRepair(_) => repair_plan(&conn, config),
        Op::Log { mod_name, limit } => log(&conn, mod_name.as_deref(), *limit),
        Op::Saves => super::super::saves::list(config),
        Op::LayoutReport => Ok(layouts::layout_report(config)),
        Op::SaveShow { slot, find } => super::super::saves::show(config, slot, find.as_deref()),
        Op::SpawnProject {
            name,
            location,
            mod_type,
            author,
            version,
            description,
        } => {
            let mtype = crate::sdk::ProjectType::parse(mod_type).ok_or_else(|| {
                crate::error::PailuneError::Invalid(format!(
                    "unknown mod type '{mod_type}'; use 'asi' or 'json'"
                ))
            })?;
            let cfg = crate::sdk::ProjectConfig {
                name: name.clone(),
                mod_type: mtype,
                author: author.clone().unwrap_or_default(),
                version: version.clone().unwrap_or_else(|| "1.0".into()),
                description: description.clone().unwrap_or_default(),
                target_dir: location.clone(),
            };
            let rep = crate::sdk::scaffold_project(&cfg)?;
            Ok(Report {
                text: format!(
                    "Scaffolded {} project '{}' at {}",
                    mtype.as_str(),
                    name,
                    rep.project_dir.display()
                ),
                data: serde_json::json!({
                    "project_dir": rep.project_dir.display().to_string(),
                    "mod_type": mtype.as_str(),
                    "files": rep.files_created,
                }),
            })
        }
        Op::ExportProject {
            project_path,
            output_path,
            stage,
        } => {
            let out_dir = output_path.clone().unwrap_or_else(|| paths.exports.clone());
            let stage_dir = if *stage {
                Some(paths.staging.as_path())
            } else {
                None
            };
            let res = crate::sdk::export_project(project_path, &out_dir, stage_dir)?;
            Ok(Report {
                text: format!("Exported mod to {}", res.archive_path.display()),
                data: serde_json::json!({
                    "archive_path": res.archive_path.display().to_string(),
                    "file_count": res.file_count,
                    "total_bytes": res.total_bytes,
                }),
            })
        }
        Op::BuildProject {
            project_path,
            release,
            stage,
        } => {
            let mut rep = crate::sdk::build_project(project_path, *release)?;
            if *stage {
                let staged = crate::sdk::stage_built_project(
                    project_path,
                    &rep.binary_path,
                    &paths.staging,
                )?;
                rep.staged_path = Some(staged);
            }
            let staged_msg = match &rep.staged_path {
                Some(p) => format!(" and staged to {}", p.display()),
                None => String::new(),
            };
            Ok(Report {
                text: format!(
                    "Built {} mod '{}'{staged_msg}",
                    rep.mod_type.as_str(),
                    rep.name
                ),
                data: serde_json::json!({
                    "name": rep.name,
                    "mod_type": rep.mod_type.as_str(),
                    "binary_path": rep.binary_path.display().to_string(),
                    "staged_path": rep.staged_path.map(|p| p.display().to_string()),
                    "output_log": rep.output_log,
                }),
            })
        }
        Op::ReadPluginLog { name, limit } => {
            let lines = crate::sdk::read_plugin_log(&config.game.dir, name, *limit)?;
            Ok(Report {
                text: format!("Read {} line(s) from {name}.log", lines.len()),
                data: serde_json::json!({
                    "name": name,
                    "lines": lines,
                }),
            })
        }
        _ => Ok(backups(paths)),
    }
}
