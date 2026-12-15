//! Installing a previewed collection, updating it, and removing an installed one.

use crate::db;
use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::nexus::collection::{self, Collection, Member};
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Installs the previewed collection, or updates the installed one.
    pub(super) fn install_preview(&mut self) -> Result<StatusLine> {
        let latest = self
            .nexus
            .preview
            .take()
            .ok_or_else(|| PailuneError::Invalid("no collection selected".into()))?;
        let others: Vec<Collection> = self
            .nexus
            .collections
            .iter()
            .filter(|c| c.slug != latest.slug)
            .cloned()
            .collect();
        let (plan, stored) = match self.installed(&latest.slug).cloned() {
            Some(installed) => {
                let plan = collection::plan_update(&installed, &latest, &others);
                // Keep what is staged for members that did not change.
                let members = latest
                    .members
                    .iter()
                    .map(|m| {
                        let old = installed.members.iter().find(|o| o.mod_id == m.mod_id);
                        let unchanged = old.filter(|o| o.file_id == m.file_id);
                        Member {
                            mod_name: unchanged.and_then(|o| o.mod_name.clone()),
                            selected: m.selected || old.is_some_and(|o| o.selected),
                            ..m.clone()
                        }
                    })
                    .collect();
                (plan, Collection { members, ..latest })
            }
            None => {
                let download = latest
                    .members
                    .iter()
                    .filter(|m| m.selected)
                    .map(|m| (m.clone(), None))
                    .collect();
                (
                    collection::UpdatePlan {
                        download,
                        remove: Vec::new(),
                    },
                    latest,
                )
            }
        };
        db::collections::save(&mut self.conn, &stored)?;
        let premium = self.can_download();
        if premium {
            plan.download
                .iter()
                .for_each(|(m, replace)| self.download_member(&stored.slug, m, replace.clone()));
        }
        plan.remove.iter().for_each(|name| {
            self.submit(JobKind::Remove(name.clone()));
        });
        self.nexus.collections = db::collections::load(&self.conn)?;
        let n = plan.download.len();
        Ok(match premium {
            true => StatusLine::new(
                Level::Info,
                format!("{}: downloading {n} mod(s)…", stored.name),
            ),
            false => StatusLine::new(
                Level::Warning,
                format!(
                    "{}: {n} mod(s) to download — open each on Nexus (Collections section) and click \"Mod Manager Download\"",
                    stored.name
                ),
            ),
        })
    }

    /// Removes the collection and the mods no other collection uses.
    pub(super) fn uninstall(&mut self, slug: &str) -> Result<StatusLine> {
        self.confirm = None;
        let target = self
            .installed(slug)
            .cloned()
            .ok_or_else(|| PailuneError::Invalid(format!("no collection {slug}")))?;
        let remove = collection::exclusive_mods(&target, &self.nexus.collections);
        remove.iter().for_each(|name| {
            self.submit(JobKind::Remove(name.clone()));
        });
        db::collections::delete(&self.conn, slug)?;
        self.nexus.collections = db::collections::load(&self.conn)?;
        Ok(StatusLine::new(
            Level::Info,
            format!("Uninstalling {} ({} mod(s))…", target.name, remove.len()),
        ))
    }
}
