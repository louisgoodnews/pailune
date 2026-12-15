//! The Nexus client's requests for mod info, files, download links and collections.

use super::super::{DownloadLink, NxmLink};
use super::APP_NAME;
use super::APP_VERSION;
use super::Client;
use super::client::COLLECTION_QUERY;
use super::encode;
use super::explain;
use crate::error::{PailuneError, Result};

impl Client {
    /// Requests CDN links; `nxm` supplies the key/expiry needed by free accounts.
    pub fn download_links(
        &self,
        mod_id: u64,
        file_id: u64,
        nxm: Option<&NxmLink>,
    ) -> Result<Vec<DownloadLink>> {
        let query = nxm
            .and_then(|link| link.key.as_ref().zip(link.expires))
            .map(|(key, expires)| format!("?key={}&expires={expires}", encode(key)))
            .unwrap_or_default();
        self.get_json(&format!(
            "/games/{}/mods/{mod_id}/files/{file_id}/download_link.json{query}",
            self.domain
        ))
    }

    /// Opens a streaming download from byte `offset` (resume when > 0).
    /// Returns the remaining length, whether the server honoured the range
    /// (HTTP 206), and the body reader.
    pub fn open_download(
        &self,
        uri: &str,
        offset: u64,
    ) -> Result<(Option<u64>, bool, impl std::io::Read + use<>)> {
        let request = self.downloads.get(uri);
        let request = match offset {
            0 => request,
            from => request.header("Range", format!("bytes={from}-")),
        };
        let response = request.call().map_err(explain)?;
        let partial = response.status() == 206;
        let length = response.body().content_length();
        Ok((length, partial, response.into_body().into_reader()))
    }

    /// Files whose content has this MD5, as `(mod id, file id)` pairs; an
    /// unknown hash gives an empty list.
    pub fn md5_search(&self, md5: &str) -> Result<Vec<(u64, u64)>> {
        let path = format!("/games/{}/mods/md5_search/{md5}.json", self.domain);
        let hits: Vec<serde_json::Value> = match self.get_json(&path) {
            Ok(hits) => hits,
            Err(PailuneError::Invalid(msg)) if msg.contains("not found") => return Ok(Vec::new()),
            Err(err) => return Err(err),
        };
        Ok(hits
            .iter()
            .filter_map(|h| {
                let mod_id = h.get("mod")?.get("mod_id")?.as_u64()?;
                Some((mod_id, h.get("file_details")?.get("file_id")?.as_u64()?))
            })
            .collect())
    }

    /// Fetches a collection revision (latest when `revision` is `None`)
    /// through the v2 GraphQL API.
    pub fn collection(
        &self,
        slug: &str,
        revision: Option<u32>,
    ) -> Result<super::super::collection::Collection> {
        let body = serde_json::json!({
            "query": COLLECTION_QUERY,
            "variables": { "slug": slug, "domain": self.domain, "revision": revision },
        });
        super::super::limits::allow().map_err(PailuneError::Invalid)?;
        let mut reply = self
            .agent
            .post(format!("{}/v2/graphql", self.api))
            .header("apikey", &self.key)
            .header("Application-Name", APP_NAME)
            .header("Application-Version", APP_VERSION)
            .send_json(&body)
            .map_err(explain)?;
        super::super::limits::record(reply.headers());
        let response: serde_json::Value = reply.body_mut().read_json().map_err(explain)?;
        super::super::collection::from_graphql(slug, &response).ok_or_else(|| {
            let detail = response
                .get("errors")
                .map(|e| e.to_string())
                .unwrap_or_else(|| "no such collection".into());
            PailuneError::Invalid(format!("collection {slug}: {detail}"))
        })
    }
}
