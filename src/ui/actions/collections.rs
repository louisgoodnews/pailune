//! Nexus collections: preview, install, update, enable, uninstall.

mod install;
mod members;

use crate::db;
use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::mod_engine::registry;
use crate::nexus::NxmLink;
use crate::nexus::collection::{self, Collection};
use crate::ui::{Level, NexusAction, PailuneApp, StatusLine};

/// An informational status line.
fn info(text: impl Into<String>) -> Result<Option<StatusLine>> {
    Ok(Some(StatusLine::new(Level::Info, text)))
}

impl PailuneApp {
    /// Handles the collection-related Nexus actions.
    pub(super) fn collection_action(&mut self, action: NexusAction) -> Result<Option<StatusLine>> {
        match action {
            NexusAction::FetchCollection => {
                let slug =
                    collection::parse_slug(&self.nexus.collection_draft).ok_or_else(|| {
                        PailuneError::Invalid("enter a collection slug or URL".into())
                    })?;
                self.submit(JobKind::FetchCollection {
                    slug,
                    revision: None,
                });
                info("Fetching collection…")
            }
            NexusAction::UpdateCollection(slug) => {
                self.submit(JobKind::FetchCollection {
                    slug,
                    revision: None,
                });
                info("Checking for a newer revision…")
            }
            NexusAction::ToggleMember(position) => {
                if let Some(m) = self
                    .nexus
                    .preview
                    .as_mut()
                    .and_then(|c| c.members.get_mut(position))
                {
                    m.selected = !m.optional || !m.selected;
                }
                Ok(None)
            }
            NexusAction::ClosePreview => {
                self.nexus.preview = None;
                Ok(None)
            }
            NexusAction::InstallCollection => self.install_preview().map(Some),
            NexusAction::CollectionEnabled(slug, enabled) => {
                let names = self.member_names(&slug);
                self.update_registry(|r| {
                    Ok(names
                        .iter()
                        .fold(r.clone(), |r, n| registry::with_enabled(&r, n, enabled)))
                })?;
                info(format!(
                    "{} mod(s) {} — press Apply",
                    names.len(),
                    if enabled { "enabled" } else { "disabled" }
                ))
            }
            NexusAction::UninstallCollection(slug) => self.uninstall(&slug).map(Some),
            NexusAction::OpenMemberPage(mod_id, file_id) => {
                let url = format!(
                    "https://www.nexusmods.com/{}/mods/{mod_id}?tab=files&file_id={file_id}",
                    self.config.nexus.domain
                );
                self.open_path(std::path::Path::new(&url))?;
                info(
                    "Click \"Mod Manager Download\" on the page; Pailune picks the file up automatically",
                )
            }
            _ => Ok(None),
        }
    }

    /// Premium accounts download directly; free accounts via the website.
    pub(super) fn can_download(&self) -> bool {
        self.nexus.user.as_ref().is_some_and(|u| u.is_premium)
    }

    /// A fetched collection: shown for review (install or update).
    pub(super) fn on_collection(&mut self, fetched: Collection) -> StatusLine {
        let text = match self.installed(&fetched.slug) {
            Some(c) if c.revision == fetched.revision => {
                format!("{} is up to date (revision {})", c.name, c.revision)
            }
            Some(c) => format!(
                "{}: revision {} available (installed {})",
                c.name, fetched.revision, c.revision
            ),
            None => format!(
                "{}: {} mod(s) — choose optional mods and install",
                fetched.name,
                fetched.members.len()
            ),
        };
        self.nexus.preview = Some(fetched);
        StatusLine::new(Level::Info, text)
    }

    /// After a member download: refresh and apply the curator's order.
    pub(super) fn after_member_installed(&mut self, slug: &str) -> Result<()> {
        self.nexus.collections = db::collections::load(&self.conn)?;
        let names = self.member_names(slug);
        self.update_registry(|r| Ok(registry::arranged(r, &names)))
    }

    /// The collection that waits for this file, if any (free accounts).
    pub(super) fn pending_member(&self, link: &NxmLink) -> Option<String> {
        self.nexus.collections.iter().find_map(|c| {
            c.members
                .iter()
                .any(|m| {
                    m.selected
                        && m.mod_name.is_none()
                        && m.mod_id == link.mod_id
                        && m.file_id == link.file_id
                })
                .then(|| c.slug.clone())
        })
    }
}
