//! Classification of the mod formats of BUG-001 once they are staged.

use crate::mod_engine::model::ModKind;
use crate::mod_engine::registry;
use crate::mod_engine::tests::{fixture, write};
use crate::mod_engine::{install, plan};

/// Stages `src_name` from the sources folder and returns its scanned kind.
fn staged_kind(fx: &crate::mod_engine::tests::Fixture, src_name: &str) -> ModKind {
    let name = install::import(&fx.sources.join(src_name), &fx.staging).unwrap();
    registry::scan(&fx.staging).unwrap()[&name].kind
}

/// A RAW mod in a wrapper folder with its manifest classifies as RAW.
#[test]
fn raw_mod_with_wrapper_and_manifest_is_raw() {
    let fx = fixture();
    write(
        &fx.sources
            .join("Radial/Better_Radial_Menus/files/0012/ui/menu.xml"),
        "<menu/>",
    );
    write(
        &fx.sources.join("Radial/Better_Radial_Menus/manifest.json"),
        "{}",
    );
    assert_eq!(staged_kind(&fx, "Radial"), ModKind::Raw);
}

/// A RAW mod with `files/` at its root classifies as RAW.
#[test]
fn raw_mod_at_the_mod_root_is_raw() {
    let fx = fixture();
    write(&fx.sources.join("Flat/files/0012/ui/menu.xml"), "<menu/>");
    write(&fx.sources.join("Flat/manifest.json"), "{}");
    assert_eq!(staged_kind(&fx, "Flat"), ModKind::Raw);
}

/// A single JSON byte patch classifies as JSON.
#[test]
fn json_byte_patch_is_json() {
    let fx = fixture();
    write(&fx.sources.join("Stacks/MEGA_STACKS_999999.json"), "{}");
    assert_eq!(staged_kind(&fx, "Stacks"), ModKind::Json);
}

/// A prebuilt group with its own `meta/` classifies as overlay and links nothing into `bin64`.
#[test]
fn overlay_mod_with_own_meta_is_overlay_and_links_nothing_to_bin64() {
    let fx = fixture();
    write(&fx.sources.join("Ovl/0036/0.paz"), "paz");
    write(&fx.sources.join("Ovl/0036/0.pamt"), "pamt");
    write(&fx.sources.join("Ovl/meta/0.papgt"), "papgt");
    assert_eq!(staged_kind(&fx, "Ovl"), ModKind::Overlay);
    let link_plan = plan::build(
        &fx.config,
        &fx.staging,
        &crate::mod_engine::tests::enabled_registry(&fx),
    )
    .unwrap();
    assert!(
        link_plan
            .ops
            .iter()
            .all(|op| !op.target.to_string_lossy().contains("mods"))
    );
}
