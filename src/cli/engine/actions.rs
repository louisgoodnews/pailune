//! Runs CLI actions on the engine and waits for their jobs to settle.

use super::super::ops::Op;
use super::JOB_TIMEOUT;
use crate::mod_engine::model::MoveTo;
use crate::ui::{Action, BackupAction, DeployAction, JobState, ModAction, NexusAction};
use crate::ui::{PailuneApp, ProfileAction};
use std::time::{Duration, Instant};

/// The UI actions an operation corresponds to.
pub(super) fn actions(op: &Op) -> Vec<Action> {
    let m = Action::Mod;
    match op.clone() {
        Op::SetEnabled { names, enabled } => names
            .into_iter()
            .map(|n| m(ModAction::SetEnabled(n, enabled)))
            .collect(),
        Op::SetAll(enabled) => vec![m(ModAction::SetAll(enabled))],
        Op::Move { name, position } => vec![m(ModAction::Move(name, MoveTo::Position(position)))],
        Op::SetVariant { name, variant } => vec![m(ModAction::SetVariant(name, variant))],
        Op::Install { paths } => vec![m(ModAction::ImportPaths(paths))],
        Op::Delete { name } => vec![m(ModAction::Delete(name))],
        Op::Apply => vec![Action::Deploy(DeployAction::Apply)],
        Op::Unlink => vec![Action::Deploy(DeployAction::UnlinkAll)],
        Op::CleanSlate => vec![Action::Deploy(DeployAction::CleanSlate)],
        Op::Launch => vec![Action::Deploy(DeployAction::Launch)],
        Op::ProfileSave { name } => vec![Action::Profile(ProfileAction::Save(name))],
        Op::ProfileLoad { name } => vec![Action::Profile(ProfileAction::Load(name))],
        Op::Backup { full } => vec![Action::Backup(BackupAction::Create { full })],
        Op::RestoreBackup { path } => vec![Action::Backup(BackupAction::Restore(path))],
        Op::BackupSaves => vec![Action::Backup(BackupAction::BackUpSaves)],
        Op::CheckUpdates => vec![Action::Nexus(NexusAction::CheckUpdates)],
        _ => Vec::new(),
    }
}

/// Polls until no job is queued or running (or the timeout passes).
pub(super) fn settle(app: &mut PailuneApp) {
    let start = Instant::now();
    loop {
        app.poll();
        let busy = app
            .jobs
            .iter()
            .any(|j| matches!(j.state, JobState::Queued | JobState::Running));
        if !busy || start.elapsed() > JOB_TIMEOUT {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
