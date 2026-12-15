//! Deploys the archives of the mods, and finds a mod's place in the list.

use crate::error::Result;
use crate::jobs::context::JobContext;
use crate::mod_engine::model::ModEntry;
use crate::overlay;
use crate::overlay::OverlayPlan;

/// Deploys in-place archives and archive overlay groups.
pub(super) fn deploy_archives(
    ctx: &JobContext,
    info: &crate::steam::SteamInfo,
    input: &mut overlay::OverlayInput,
) -> Result<(Option<crate::inplace::InPlacePlan>, Option<OverlayPlan>)> {
    if input.is_empty() && input.inplace.is_empty() {
        let _ = std::fs::remove_dir_all(&ctx.paths.overlay);
        return Ok((None, None));
    }

    use crate::error::IoContext;
    let store = crate::inplace::Store {
        root: ctx.paths.game_backup.clone(),
    };

    let patch_mods = overlay::patches::read_all(&input.patches);
    let mut wanted = overlay::patches::wanted(&patch_mods);
    wanted.paths.extend(input.packs.keys().cloned());
    wanted.paths.extend(input.inplace.keys().cloned());
    wanted.paths.extend(
        input
            .text_patches
            .iter()
            .map(|(_, target, _)| target.clone()),
    );

    let papgt_bytes = match std::fs::read(crate::symlink::bak_path(&info.meta_dir.join("0.papgt")))
    {
        Ok(b) => b,
        Err(_) => {
            let live = info.meta_dir.join("0.papgt");
            std::fs::read(&live).at(&live)?
        }
    };
    let base = crate::paz::vanilla::load_cached(&info.game_dir, &papgt_bytes, &wanted)?;

    let mut inplace_files = std::collections::BTreeMap::new();
    for (vpath, source) in std::mem::take(&mut input.inplace) {
        if base.locate(&vpath).is_some() {
            inplace_files.insert(vpath, source);
        } else {
            input.packs.insert(vpath, source);
        }
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let (inplace_plan, current_papgt_bytes) = if !inplace_files.is_empty() {
        let plan = crate::inplace::build(
            &info.game_dir,
            &store,
            &info.meta_dir,
            &base,
            &inplace_files,
            now,
        )?;
        let serialized_papgt = crate::paz::papgt::serialize(&plan.papgt)?;
        (Some(plan), serialized_papgt)
    } else {
        (None, papgt_bytes)
    };

    let overlay_plan = if !input.is_empty() {
        let pathc = if input.packs.keys().any(|v| v.ends_with(".dds")) {
            Some(
                std::fs::read(crate::symlink::bak_path(&info.meta_dir.join("0.pathc")))
                    .or_else(|_| std::fs::read(info.meta_dir.join("0.pathc")))
                    .at(&info.meta_dir.join("0.pathc"))?,
            )
        } else {
            None
        };
        let plan = overlay::build::build_from(
            info,
            &current_papgt_bytes,
            pathc.as_deref(),
            input,
            &ctx.paths.overlay,
        )?;
        Some(plan)
    } else {
        let _ = std::fs::remove_dir_all(&ctx.paths.overlay);
        None
    };

    Ok((inplace_plan, overlay_plan))
}

/// 1-based load-order position of a mod.
pub(super) fn position(mods: &[ModEntry], name: &str) -> usize {
    mods.iter()
        .position(|m| m.name == name)
        .map_or(0, |i| i + 1)
}
