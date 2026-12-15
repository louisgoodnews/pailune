//! Builds the overlay from the mods' patches.

use super::super::{OverlayInput, OverlayPlan};
use super::free_names;
use super::is_texture;
use super::pack;
use super::prebuilt_crc;
use super::snapshot;
use super::write_file;
use crate::error::{PailuneError, Result};
use crate::mod_engine::plan::LinkOp;
use crate::paz::pathc;
use crate::paz::pathc::Pathc;
use crate::paz::{papgt, vanilla};
use crate::steam::SteamInfo;
use std::fs;
use std::path::{Path, PathBuf};

/// Builds the overlay into `out_dir` and returns the links that deploy it.
/// Requires the vanilla `meta/0.papgt.bak` snapshot; nothing in the game
/// directory is touched here.
#[allow(dead_code)]
pub fn build(info: &SteamInfo, input: &OverlayInput, out_dir: &Path) -> Result<OverlayPlan> {
    let textures = input.packs.keys().any(|v| is_texture(v));
    let pathc = match textures {
        true => Some(snapshot(info, "0.pathc")?),
        false => None,
    };
    build_from(
        info,
        &snapshot(info, "0.papgt")?,
        pathc.as_deref(),
        input,
        out_dir,
    )
}

/// [`build`] with explicit vanilla `0.papgt` bytes (used for dry runs).
pub fn build_from(
    info: &SteamInfo,
    vanilla_bytes: &[u8],
    vanilla_pathc: Option<&[u8]>,
    input: &OverlayInput,
    out_dir: &Path,
) -> Result<OverlayPlan> {
    let patch_mods = super::super::patches::read_all(&input.patches);
    let mut wanted = super::super::patches::wanted(&patch_mods);
    wanted.paths.extend(input.packs.keys().cloned());
    wanted.paths.extend(input.inplace.keys().cloned());
    wanted.paths.extend(
        input
            .text_patches
            .iter()
            .map(|(_, target, _)| target.clone()),
    );
    let base = vanilla::load_cached(&info.game_dir, vanilla_bytes, &wanted)?;
    let _ = fs::remove_dir_all(out_dir);
    let (mut patched, mut patch_notes) =
        super::super::patches::apply_all(&info.game_dir, &base, &patch_mods, &input.packs);
    super::super::patches::apply_text(
        &info.game_dir,
        &base,
        &input.text_patches,
        &input.packs,
        &mut patched,
        &mut patch_notes,
    );
    let own = !input.packs.is_empty() || !patched.is_empty();
    let mut textures = match vanilla_pathc {
        Some(bytes) => pathc::parse(bytes)?,
        None => Pathc::empty(),
    };
    let (packed, skipped) = match own {
        true => pack(input, &patched, &base, &mut textures)?,
        false => (Vec::new(), Vec::new()),
    };
    let texture_count = packed.iter().filter(|p| is_texture(&p.vpath)).count();
    let replaced = packed.iter().filter(|p| base.replaces(&p.vpath)).count();
    let packed_count = packed.len();
    // Own groups (main, then one per data table) first, then prebuilt
    // groups, later mods before earlier ones (higher priority).
    let sets = super::super::groups::split(packed);
    let names = free_names(
        &info.game_dir,
        &base.group_names(),
        sets.len() + input.prebuilt.len(),
    );
    let mut groups: Vec<(String, u32, PathBuf)> = Vec::new();
    let mut names = names.into_iter();
    for set in sets {
        let name = names.next().unwrap_or_default();
        let dir = out_dir.join(&name);
        let crc = super::super::groups::write_group(set, &dir)?;
        groups.push((name, crc, dir));
    }
    input
        .prebuilt
        .iter()
        .rev()
        .zip(names)
        .try_for_each(|(folder, name)| {
            groups.push((name, prebuilt_crc(folder)?, folder.clone()));
            Ok::<(), PailuneError>(())
        })?;
    let entries: Vec<(String, u32)> = groups.iter().map(|(n, c, _)| (n.clone(), *c)).collect();
    let table = papgt::serialize(&vanilla::register(&base.papgt, &entries))?;
    let papgt_path = out_dir.join("meta/0.papgt");
    write_file(&papgt_path, &table)?;
    // A rebuilt texture table is deployed only when textures were packed.
    let pathc_link = match (texture_count, vanilla_pathc) {
        (0, _) | (_, None) => None,
        (_, Some(_)) => {
            let path = out_dir.join("meta/0.pathc");
            write_file(&path, &pathc::serialize(&textures))?;
            Some(LinkOp {
                source: path,
                target: info.meta_dir.join("0.pathc"),
            })
        }
    };
    let links = groups
        .iter()
        .map(|(name, _, dir)| LinkOp {
            source: dir.clone(),
            target: info.game_dir.join(name),
        })
        .chain(std::iter::once(LinkOp {
            source: papgt_path,
            target: info.meta_dir.join("0.papgt"),
        }))
        .chain(pathc_link)
        .collect();
    Ok(OverlayPlan {
        links,
        packed: packed_count,
        replaced,
        groups: groups.into_iter().map(|(n, _, _)| n).collect(),
        skipped,
        patch_notes,
    })
}
