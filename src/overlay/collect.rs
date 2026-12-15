//! Gathering packable files and prebuilt groups from the enabled mods.

use super::OverlayInput;
use crate::error::Result;
use crate::inplace::is_inplace_candidate;
use crate::mod_engine::model::Registry;
use crate::mod_engine::plan::{Placement, deployable_files, text_target, virtual_path};
use std::path::{Path, PathBuf};

/// Walks every enabled mod in load order.
pub fn collect(staging: &Path, registry: &Registry) -> Result<OverlayInput> {
    registry
        .mods
        .iter()
        .filter(|m| m.enabled)
        .try_fold(OverlayInput::default(), |mut input, m| {
            let root = staging.join(&m.name);
            deployable_files(&root, m.variant.as_deref())?
                .into_iter()
                .for_each(|f| match f.place {
                    Placement::Pack => add_pack(&mut input, &f.rel, f.source),
                    Placement::JsonPatch => input.patches.push((m.name.clone(), f.source)),
                    Placement::TextPatch => input.text_patches.extend(
                        text_target(&f.rel).map(|target| (m.name.clone(), target, f.source)),
                    ),
                    Placement::PrebuiltGroup => {
                        // The group folder is the file's parent (inside a variant, too).
                        let group = f
                            .source
                            .parent()
                            .map(Path::to_path_buf)
                            .filter(|g| !input.prebuilt.contains(g));
                        input.prebuilt.extend(group);
                    }
                    _ => {}
                });
            Ok(input)
        })
}

/// Adds a packed file to the overlay input, as an in-place candidate or a pack entry. A file that
/// replaces an earlier one counts as a conflict.
fn add_pack(input: &mut OverlayInput, rel: &Path, source: PathBuf) {
    let Some(vpath) = virtual_path(rel) else {
        return;
    };
    let replaced = match is_inplace_candidate(&vpath) {
        true => input.inplace.insert(vpath, source),
        false => input.packs.insert(vpath, source),
    };
    input.conflicts += usize::from(replaced.is_some());
}
