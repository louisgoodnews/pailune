//! Where each kind of mod file is placed, or skipped.

use crate::mod_engine::plan::{self, Placement};
use std::path::Path;

/// Each kind of file in a mod is placed in the right spot, or skipped.
#[test]
fn placement_rules() {
    use crate::mod_engine::plan::PazFormat;
    let at = |p: &str| plan::placement(Path::new(p));
    assert_eq!(at("x/Mod.ASI"), Placement::Bin64);
    assert_eq!(at("bin64/foo.txt"), Placement::Mirror);
    assert_eq!(
        at("meta/0.papgt"),
        Placement::Skip,
        "Pailune generates game metadata"
    );
    assert_eq!(at("0036/0.paz"), Placement::PrebuiltGroup);
    assert_eq!(at("0036/0.pamt"), Placement::PrebuiltGroup);
    assert_eq!(at("Mod/files/0012/ui/a.xml"), Placement::Pack);
    assert_eq!(at("0012/ui/a.xml"), Placement::Pack);
    assert_eq!(at("Mod/files/0012/ui/a.dds"), Placement::Pack);
    assert_eq!(at("cfg/a.json"), Placement::JsonPatch);
    assert_eq!(at("Mod/mod.json"), Placement::Skip);
    assert_eq!(at("tex/x.bin"), Placement::NeedsPaz(PazFormat::Unplaced));
    assert_eq!(at("Mod/manifest.json"), Placement::Skip);
    assert_eq!(at("tex/hair.dds"), Placement::NeedsPaz(PazFormat::Unplaced));
    assert_eq!(at("readme.md"), Placement::Skip);
}
