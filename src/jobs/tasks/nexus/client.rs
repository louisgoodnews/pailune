//! Builds the Nexus client from the configured key and validates the key.

use crate::error::{PailuneError, Result};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::nexus::api::Client;
use crate::nexus::key;

/// A client for the configured game and API root.
pub(super) fn nexus_client(ctx: &JobContext, key: &str) -> Client {
    let api = ctx
        .config
        .nexus
        .api_url
        .as_deref()
        .unwrap_or(crate::nexus::api::DEFAULT_API);
    Client::with_api(key, &ctx.config.nexus.domain, api)
}

/// A client authenticated with the stored API key.
pub(super) fn client(ctx: &JobContext) -> Result<Client> {
    key::load(&ctx.paths.nexus_key)
        .map(|k| nexus_client(ctx, &k))
        .ok_or_else(|| PailuneError::Invalid("set a Nexus API key first".into()))
}

/// Checks the stored API key and returns the account.
pub fn validate(ctx: &JobContext) -> Result<JobOutput> {
    client(ctx)?.validate().map(JobOutput::User)
}
