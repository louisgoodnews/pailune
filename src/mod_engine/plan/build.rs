//! Builds the link plan from the mods and the installer.

use super::super::model::Registry;
use super::LinkOp;
use super::LinkPlan;
use super::deployable_files;
use super::destination;
use crate::config::Config;
use crate::error::Result;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The mod's FOMOD installer; `Err` with the reason when it is broken.
pub fn installer(mod_root: &Path) -> std::result::Result<Option<crate::fomod::Config>, String> {
    crate::fomod::load(mod_root).map_err(|err| err.to_string())
}

/// Every link one mod would create, before conflict resolution.
pub fn mod_ops(
    config: &Config,
    staging: &Path,
    name: &str,
    variant: Option<&str>,
) -> Result<Vec<LinkOp>> {
    Ok(deployable_files(&staging.join(name), variant)?
        .into_iter()
        .filter_map(|f| {
            destination(config, &f.rel, f.place).map(|target| LinkOp {
                source: f.source,
                target,
            })
        })
        .collect())
}

/// Builds the link plan for every enabled mod, in load order.
///
/// When two mods provide the same target, the later one wins and the
/// collision is counted in [`LinkPlan::conflicts`].
pub fn build(config: &Config, staging: &Path, registry: &Registry) -> Result<LinkPlan> {
    let candidates = registry
        .mods
        .iter()
        .filter(|m| m.enabled)
        .map(|m| mod_ops(config, staging, &m.name, m.variant.as_deref()))
        .collect::<Result<Vec<_>>>()?;
    let total: usize = candidates.iter().map(Vec::len).sum();
    let merged: BTreeMap<PathBuf, PathBuf> = candidates
        .into_iter()
        .flatten()
        .map(|op| (op.target, op.source))
        .collect();
    Ok(LinkPlan {
        conflicts: total - merged.len(),
        ops: merged
            .into_iter()
            .map(|(target, source)| LinkOp { source, target })
            .collect(),
    })
}
