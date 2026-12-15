//! Downloading the missing mods of a mod list and opening their Nexus pages.

use crate::error::{PailuneError, Result};
use crate::jobs::JobKind;
use crate::nexus::download::DownloadJob;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    pub(super) fn download_missing(&mut self) -> Result<StatusLine> {
        if !self.can_download() {
            return Err(PailuneError::Invalid(
                "direct downloads need a Premium account — open each mod's page instead".into(),
            ));
        }
        let jobs: Vec<DownloadJob> = self
            .mods
            .list_import
            .iter()
            .flat_map(|i| i.missing.iter())
            .filter_map(|m| m.nexus.as_ref())
            .map(|n| DownloadJob {
                mod_id: n.mod_id,
                file_id: n.file_id,
                nxm: None,
                replace: None,
                collection: None,
            })
            .collect();
        let count = jobs.len();
        jobs.into_iter().for_each(|job| {
            self.submit(JobKind::Download(job));
        });
        Ok(StatusLine::new(
            Level::Info,
            format!("Downloading {count} missing mod(s)…"),
        ))
    }

    pub(super) fn open_missing(&mut self, index: usize) -> Result<()> {
        let nexus = self
            .mods
            .list_import
            .as_ref()
            .and_then(|i| i.missing.get(index))
            .and_then(|m| m.nexus.clone())
            .ok_or_else(|| PailuneError::Invalid("this mod did not come from Nexus".into()))?;
        let url = format!(
            "https://www.nexusmods.com/{}/mods/{}?tab=files&file_id={}",
            self.config.nexus.domain, nexus.mod_id, nexus.file_id
        );
        self.open_path(std::path::Path::new(&url))
    }
}
