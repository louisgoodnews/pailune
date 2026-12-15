//! Starting or dropping an incoming download request the user has decided on.

use crate::error::Result;
use crate::jobs::JobKind;
use crate::nexus::download::DownloadJob;
use crate::ui::{Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Starts or drops a confirmed incoming download.
    pub(super) fn resolve_incoming(
        &mut self,
        index: usize,
        accept: bool,
    ) -> Result<Option<StatusLine>> {
        if index >= self.nexus.incoming.len() {
            return Ok(None);
        }
        let incoming = self.nexus.incoming.remove(index);
        if !accept {
            return Ok(Some(StatusLine::new(
                Level::Info,
                "Download request ignored",
            )));
        }
        let link = incoming.link;
        // "Update…" on a free account: the next file of that mod replaces it.
        let replace = self.nexus.replace_target.clone().filter(|name| {
            self.registry.mods.iter().any(|m| {
                &m.name == name && m.nexus.as_ref().is_some_and(|n| n.mod_id == link.mod_id)
            })
        });
        let job = DownloadJob {
            mod_id: link.mod_id,
            file_id: link.file_id,
            nxm: Some(link),
            replace,
            collection: None,
        };
        self.submit(JobKind::Download(job));
        Ok(Some(StatusLine::new(Level::Info, "Download started…")))
    }
}
