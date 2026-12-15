//! Applying a successful job's output to the UI state, and its follow-ups.

use crate::jobs::{JobKind, JobOutput};
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Applies a successful job's output to the UI state.
    pub(super) fn on_success(&mut self, id: u64, kind: JobKind, output: JobOutput) {
        let changes_mods = matches!(
            kind,
            JobKind::Import { .. }
                | JobKind::Download(_)
                | JobKind::Remove(_)
                | JobKind::CleanSlate
        );
        if changes_mods {
            self.request_conflicts();
        }
        match (&kind, output) {
            (_, JobOutput::Collection(fetched)) => self.status = self.on_collection(fetched),
            (_, JobOutput::Conflicts(generation, report)) => {
                if generation == self.mods.conflict_generation {
                    self.mods.conflicts = report;
                }
            }
            (_, JobOutput::User(user)) => {
                let tier = if user.is_premium {
                    "Premium"
                } else {
                    "free account"
                };
                self.status = StatusLine::new(
                    Level::Success,
                    format!("Signed in as {} ({tier})", user.name),
                );
                self.nexus.user = Some(user);
            }
            (_, JobOutput::Mod(mod_info, files)) => {
                self.status = StatusLine::new(
                    Level::Info,
                    format!("'{}' — {} file(s)", mod_info.name, files.len()),
                );
                self.nexus.browsing = Some((mod_info, files));
            }
            (_, JobOutput::Updates { outdated, failed }) => {
                self.nexus.updates = outdated.into_iter().collect();
                let failures = match failed {
                    0 => String::new(),
                    n => format!(" ({n} check(s) failed — see the Log tab)"),
                };
                self.status = match self.nexus.updates.len() {
                    0 => StatusLine::new(
                        Level::Success,
                        format!("All Nexus mods are up to date{failures}"),
                    ),
                    n => StatusLine::new(
                        Level::Warning,
                        format!("{n} mod update(s) available{failures}"),
                    ),
                };
            }
            (_, JobOutput::Described(summary)) => {
                self.nexus
                    .incoming
                    .iter_mut()
                    .filter(|i| {
                        i.link.mod_id == summary.mod_id && i.link.file_id == summary.file_id
                    })
                    .for_each(|i| i.summary = Some(summary.clone()));
            }
            (kind, JobOutput::Done(message)) => {
                self.status = StatusLine::new(Level::Success, message);
                self.after_done(id, kind);
            }
        }
    }

    /// Follow-ups of finished file jobs.
    fn after_done(&mut self, id: u64, kind: &JobKind) {
        match kind {
            JobKind::RestoreBackup(_) => self.reload_config(),
            JobKind::EditSave { slot, .. } => self.after_save_edit(slot),
            JobKind::Remove(name) => {
                let trash = crate::mod_engine::trash::list(&self.paths.trash);
                self.mods.undo = trash.into_iter().find(|i| &i.name == name).map(|i| i.id);
            }
            JobKind::Import {
                replace: Some(name),
                ..
            } => self.mark_updated(name.clone()),
            JobKind::Download(job) => {
                if let Some(name) = job.replace.clone() {
                    self.mark_updated(name);
                }
                if let Some(slug) = job.collection.clone()
                    && let Err(err) = self.after_member_installed(&slug)
                {
                    self.status = StatusLine::new(Level::Error, err.to_string());
                }
            }
            _ => {}
        }
        if matches!(kind, JobKind::Download(_) | JobKind::Import { .. }) {
            self.reapply_pending_list();
        }
        if self.launch_after == Some(id) {
            self.launch_after = None;
            self.status = self
                .launch_now()
                .unwrap_or_else(|e| StatusLine::new(Level::Error, e.to_string()));
        }
    }

    /// Clears update hints once a mod was replaced. Whether a redeploy is
    /// needed follows from the stored registry revision.
    fn mark_updated(&mut self, name: String) {
        self.nexus.updates.remove(&name);
        self.nexus.replace_target = None;
    }
}
