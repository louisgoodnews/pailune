//! Holding `nxm://` links for confirmation, and forwarding links for other games.

use super::PREVIOUS_HANDLER;
use crate::db;
use crate::jobs::JobKind;
use crate::nexus::download::DownloadJob;
use crate::nexus::{handler, nxm};
use crate::ui::{Incoming, Level, PailuneApp, StatusLine};

impl PailuneApp {
    /// Holds an `nxm://` link for confirmation and looks up its names.
    pub(in crate::ui::actions) fn handle_nxm(&mut self, url: &str) -> StatusLine {
        let domain = &self.config.nexus.domain;
        let collection = nxm::parse_collection(url);
        let foreign = nxm::parse(url).is_ok_and(|link| &link.domain != domain)
            || collection.as_ref().is_some_and(|c| &c.domain != domain);
        if foreign {
            return self.forward_nxm(url);
        }
        // A collection link only fetches the list; installing needs a click.
        if let Some(link) = collection {
            self.submit(JobKind::FetchCollection {
                slug: link.slug,
                revision: link.revision,
            });
            self.focus_requested = true;
            return StatusLine::new(
                Level::Info,
                "Collection link from the browser — review it in the dialog",
            );
        }
        let checked = nxm::parse(url)
            .and_then(|link| nxm::validate(&link, &self.config.nexus.domain).map(|()| link));
        match checked {
            // The user already chose this file by installing its collection.
            Ok(link) if self.pending_member(&link).is_some() => {
                let slug = self.pending_member(&link);
                let job = DownloadJob {
                    mod_id: link.mod_id,
                    file_id: link.file_id,
                    nxm: Some(link),
                    replace: None,
                    collection: slug,
                };
                self.submit(JobKind::Download(job));
                StatusLine::new(Level::Info, "Downloading a collection member…")
            }
            Ok(link) => {
                self.submit(JobKind::DescribeFile {
                    mod_id: link.mod_id,
                    file_id: link.file_id,
                });
                self.nexus.incoming.push(Incoming {
                    link,
                    summary: None,
                });
                self.focus_requested = true;
                StatusLine::new(
                    Level::Info,
                    "Download request from the browser — confirm it in the dialog",
                )
            }
            Err(err) => StatusLine::new(Level::Error, err.to_string()),
        }
    }

    /// Hands a link for another game to the handler Pailune replaced.
    fn forward_nxm(&self, url: &str) -> StatusLine {
        let previous = db::get_value(&self.conn, PREVIOUS_HANDLER).ok().flatten();
        match previous.map(|p| handler::forward(&p, url).map(|()| p)) {
            Some(Ok(p)) => StatusLine::new(
                Level::Info,
                format!("Passed a link for another game to {p}"),
            ),
            Some(Err(err)) => StatusLine::new(Level::Error, err.to_string()),
            None => StatusLine::new(
                Level::Warning,
                "Ignored an nxm link for another game (no other handler known)",
            ),
        }
    }
}
