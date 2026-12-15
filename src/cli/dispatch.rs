//! Dispatches a parsed command to the operation that runs it and prints the result.

use super::Cli;
use super::Command;
use super::ProfileCommand;
use super::engine;
use super::ops::{Op, Report};
use super::read;
use crate::config::Config;
use crate::config::paths::DataPaths;
use crate::error::{PailuneError, Result};
use std::process::ExitCode;

/// The operation a command stands for; `confirmed` is the global `--yes` flag.
pub(super) fn op(command: Command, confirmed: bool) -> Option<Op> {
    Some(match command {
        Command::Status => Op::Status,
        Command::List => Op::List,
        Command::Profiles => Op::Profiles,
        Command::Log { mod_name, limit } => Op::Log { mod_name, limit },
        Command::Backups => Op::Backups,
        Command::Doctor { repair: false } => Op::Doctor,
        Command::Doctor { repair: true } => Op::DoctorRepair(confirmed),
        Command::Saves => Op::Saves,
        Command::LayoutReport => Op::LayoutReport,
        Command::Save { slot, find } => Op::SaveShow { slot, find },
        Command::Enable { all: true, .. } => Op::SetAll(true),
        Command::Disable { all: true, .. } => Op::SetAll(false),
        Command::Enable { names, .. } => Op::SetEnabled {
            names,
            enabled: true,
        },
        Command::Disable { names, .. } => Op::SetEnabled {
            names,
            enabled: false,
        },
        Command::Move { name, position } => Op::Move { name, position },
        Command::Variant { name, variant } => Op::SetVariant { name, variant },
        Command::Install { paths } => Op::Install { paths },
        Command::Delete { name } => Op::Delete { name },
        Command::Apply => Op::Apply,
        Command::Unlink => Op::Unlink,
        Command::CleanSlate => Op::CleanSlate,
        Command::Profile {
            action: ProfileCommand::Save { name },
        } => Op::ProfileSave { name },
        Command::Profile {
            action: ProfileCommand::Load { name },
        } => Op::ProfileLoad { name },
        Command::Export { path } => Op::ExportList { path },
        Command::Import { path } => Op::ImportList { path },
        Command::Backup { full } => Op::Backup { full },
        Command::Restore { path } => Op::RestoreBackup { path },
        Command::BackupSaves => Op::BackupSaves,
        Command::CheckUpdates => Op::CheckUpdates,
        Command::Launch => Op::Launch,
        Command::BuildProject {
            path,
            release,
            stage,
        } => Op::BuildProject {
            project_path: path,
            release,
            stage,
        },
        Command::PluginLog { name, limit } => Op::ReadPluginLog { name, limit },
        Command::Mcp => return None,
    })
}

/// Prints a line; a closed pipe (`pailune list | head`) is not an error.
fn out(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{text}");
}

/// Runs one operation: read-only ones from the database, others headlessly.
pub fn execute(op: &Op, paths: &DataPaths, config: &Config) -> Result<Report> {
    match op.read_only() {
        true => read::run(op, paths, config),
        false => engine::Engine::open(paths.clone(), config.clone())?.run(op),
    }
}

/// Runs a parsed command line and returns the process exit code.
pub fn run(cli: Cli, paths: DataPaths, config: Config) -> ExitCode {
    let (json, yes) = (cli.json, cli.yes);
    let Some(command) = cli.command else {
        // Options without a command, e.g. `pailune --json`.
        eprintln!("pailune: a command is needed — see `pailune --help`");
        return ExitCode::from(2);
    };
    let Some(op) = op(command, yes) else {
        return crate::mcp::serve(paths, config);
    };
    let outcome = match op.destructive() && !yes {
        true => Err(PailuneError::Invalid(
            "this cannot be undone from Pailune — repeat with --yes to confirm".into(),
        )),
        false => execute(&op, &paths, &config),
    };
    match (outcome, json) {
        (Ok(report), true) => {
            out(&format!(
                "{}",
                serde_json::json!({"ok": true, "message": report.text, "data": report.data})
            ));
            ExitCode::SUCCESS
        }
        (Ok(report), false) => {
            out(&report.text);
            ExitCode::SUCCESS
        }
        (Err(err), true) => {
            out(&format!(
                "{}",
                serde_json::json!({"ok": false, "message": err.to_string()})
            ));
            ExitCode::FAILURE
        }
        (Err(err), false) => {
            eprintln!("pailune: {err}");
            ExitCode::FAILURE
        }
    }
}
