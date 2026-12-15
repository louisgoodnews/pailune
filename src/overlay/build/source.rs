//! The overlay's source: a snapshot of the live files, and the vanilla PAPGT.

use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::steam::SteamInfo;
use crate::symlink::bak_path;
use std::fs;

/// Reads a vanilla `.bak` snapshot of a metadata file.
pub(super) fn snapshot(info: &SteamInfo, name: &str) -> Result<Vec<u8>> {
    let path = bak_path(&info.meta_dir.join(name));
    fs::read(&path).map_err(|_| {
        PailuneError::Invalid(format!("no vanilla metadata backup (meta/{name}.bak) yet"))
    })
}

/// The vanilla `0.papgt`: the snapshot once Pailune has deployed, else the
/// live file (still untouched then).
pub(crate) fn vanilla_papgt(info: &SteamInfo) -> Result<Vec<u8>> {
    snapshot(info, "0.papgt").or_else(|_| {
        let live = info.meta_dir.join("0.papgt");
        fs::read(&live).at(&live)
    })
}
