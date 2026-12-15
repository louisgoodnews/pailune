//! Starting a direct (Premium) download of a file of the browsed mod.

use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::nexus::download::DownloadJob;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Starts a direct (Premium) download of a file of the browsed mod.
    pub(super) fn download(&mut self, file_id: u64) -> Result<StatusLine> {
        let (mod_info, _) = self
            .nexus
            .browsing
            .clone()
            .ok_or_else(|| PailuneError::Invalid("no mod selected".into()))?;
        if self.nexus.user.as_ref().is_some_and(|u| !u.is_premium) {
            return Err(PailuneError::Invalid(
                "direct downloads need Nexus Premium — use \"Mod Manager Download\" on the website"
                    .into(),
            ));
        }
        let replace = self.nexus.replace_target.clone().filter(|name| {
            self.registry.mods.iter().any(|m| {
                &m.name == name
                    && m.nexus
                        .as_ref()
                        .is_some_and(|n| n.mod_id == mod_info.mod_id)
            })
        });
        self.submit(JobKind::Download(DownloadJob {
            mod_id: mod_info.mod_id,
            file_id,
            nxm: None,
            replace,
            collection: None,
        }));
        Ok(StatusLine::new(Level::Info, "Download started…"))
    }
}
