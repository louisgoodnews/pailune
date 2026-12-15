//! The HTTP agent and the request helpers: query encoding, the user agent and error explanations.

use crate::error::PailuneError;
use std::time::Duration;

/// Sent as `Application-Name`, as the Nexus API guidelines ask.
pub(super) const APP_NAME: &str = "Pailune";

/// Sent as `Application-Version`.
pub(super) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Percent-encodes a query value (RFC 3986 unreserved characters pass).
pub(super) fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// Builds an agent with the Pailune user agent and the given limits.
pub(super) fn agent(global: Option<Duration>, per_read: Option<Duration>) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(global)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_per_read(per_read)
        .user_agent(format!(
            "{APP_NAME}/{APP_VERSION} (Linux; {})",
            std::env::consts::ARCH
        ))
        .build();
    ureq::Agent::new_with_config(config)
}

/// Translates well-known status codes into actionable messages.
pub(super) fn explain(err: ureq::Error) -> PailuneError {
    match err {
        ureq::Error::StatusCode(401) => PailuneError::Invalid("Nexus rejected the API key".into()),
        ureq::Error::StatusCode(403) => PailuneError::Invalid(
            "Nexus refused the download — free accounts must use the website's \
             \"Mod Manager Download\" button (nxm:// link)"
                .into(),
        ),
        ureq::Error::StatusCode(404) => PailuneError::Invalid("not found on Nexus Mods".into()),
        ureq::Error::StatusCode(429) => {
            PailuneError::Invalid("Nexus rate limit reached, try later".into())
        }
        other => PailuneError::Http(other),
    }
}
