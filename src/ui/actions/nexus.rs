//! Nexus page actions; network work runs as background jobs.

mod download;
mod incoming;
mod links;

use crate::db;
use crate::error::Result;
use crate::jobs::JobKind;
use crate::nexus::{handler, key, nxm};
use crate::ui::{Level, NexusAction, PailuneApp, StatusLine};

/// Key/value entry remembering the `nxm://` handler Pailune replaced.
const PREVIOUS_HANDLER: &str = "previous_nxm_handler";

/// An informational status line.
fn info(text: impl Into<String>) -> Option<StatusLine> {
    Some(StatusLine::new(Level::Info, text))
}

impl PailuneApp {
    /// Handles Nexus page actions.
    pub(super) fn nexus_action(&mut self, action: NexusAction) -> Result<Option<StatusLine>> {
        match action {
            NexusAction::FetchCollection
            | NexusAction::ToggleMember(_)
            | NexusAction::InstallCollection
            | NexusAction::ClosePreview
            | NexusAction::UpdateCollection(_)
            | NexusAction::CollectionEnabled(..)
            | NexusAction::UninstallCollection(_)
            | NexusAction::OpenMemberPage(..) => self.collection_action(action),
            NexusAction::SaveKey => {
                key::save(&self.paths.nexus_key, &self.nexus.key_draft)?;
                self.nexus.key_draft.clear();
                self.nexus.user = None;
                match key::load(&self.paths.nexus_key) {
                    Some(_) => {
                        self.submit(JobKind::ValidateKey);
                        Ok(info("API key stored — validating…"))
                    }
                    None => Ok(info("API key removed")),
                }
            }
            NexusAction::Validate => {
                self.submit(JobKind::ValidateKey);
                Ok(info("Checking API key…"))
            }
            NexusAction::Fetch => {
                let id = nxm::parse_mod_id(&self.nexus.mod_id_draft)?;
                self.nexus.replace_target = None;
                self.submit(JobKind::FetchMod(id));
                Ok(info("Fetching mod…"))
            }
            NexusAction::Download(file_id) => self.download(file_id).map(Some),
            NexusAction::CheckUpdates => {
                self.submit(JobKind::CheckUpdates);
                Ok(info("Checking for updates…"))
            }
            NexusAction::OpenPage => {
                let domain = &self.config.nexus.domain;
                let url = match &self.nexus.browsing {
                    Some((mod_info, _)) => {
                        format!(
                            "https://www.nexusmods.com/{domain}/mods/{}?tab=files",
                            mod_info.mod_id
                        )
                    }
                    None => format!("https://www.nexusmods.com/{domain}/mods/"),
                };
                self.open_path(std::path::Path::new(&url))?;
                Ok(info(format!("Opened {url}")))
            }
            NexusAction::AcceptIncoming(index) => self.resolve_incoming(index, true),
            NexusAction::RejectIncoming(index) => self.resolve_incoming(index, false),
            NexusAction::RegisterHandler => {
                let exe = handler::own_executable()?;
                if exe.to_string_lossy().contains("/target/") {
                    tracing::warn!(exe = %exe.display(), "registering a development build as nxm handler");
                }
                let previous = handler::register(&exe)?;
                if let Some(previous) = &previous {
                    db::set_value(&self.conn, PREVIOUS_HANDLER, Some(previous))?;
                }
                self.nexus.handler_registered = handler::is_registered();
                let text = match previous {
                    Some(p) => {
                        format!("Pailune now handles nxm:// links; links for other games go to {p}")
                    }
                    None => "Pailune now handles nxm:// links".into(),
                };
                Ok(Some(StatusLine::new(Level::Success, text)))
            }
        }
    }
}
