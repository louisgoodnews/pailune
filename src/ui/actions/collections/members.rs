//! Collection lookups by slug and the queueing of member downloads.

use crate::jobs::JobKind;
use crate::nexus::collection::{Collection, Member};
use crate::nexus::download::DownloadJob;
use crate::ui::PailuneApp;

impl PailuneApp {
    /// The installed collection with this slug.
    pub(super) fn installed(&self, slug: &str) -> Option<&Collection> {
        self.nexus.collections.iter().find(|c| c.slug == slug)
    }

    /// Staged mod names of a collection, in curator order.
    pub(super) fn member_names(&self, slug: &str) -> Vec<String> {
        self.installed(slug).map_or_else(Vec::new, |c| {
            c.members
                .iter()
                .filter_map(|m| m.mod_name.clone())
                .collect()
        })
    }

    /// Queues the download of one collection member.
    pub(super) fn download_member(&mut self, slug: &str, member: &Member, replace: Option<String>) {
        let job = DownloadJob {
            mod_id: member.mod_id,
            file_id: member.file_id,
            nxm: None,
            replace,
            collection: Some(slug.into()),
        };
        self.submit(JobKind::Download(job));
    }
}
