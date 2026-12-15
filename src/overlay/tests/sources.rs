//! Writes the mod source folders the overlay test imports.

use super::texture::dds;
use super::write_group;
use crate::mod_engine::tests::{Fixture, write};
use std::fs;

/// Writes a loose file, two textures, a broken texture and a prebuilt group under the sources.
pub(super) fn write_mod_files(fx: &Fixture) {
    write(
        &fx.sources.join("Radial/Radial/files/0000/ui/title.html"),
        "<html>modded</html>",
    );
    let icon_path = fx.sources.join("Radial/Radial/files/0000/ui/icon.dds");
    fs::create_dir_all(icon_path.parent().unwrap()).unwrap();
    fs::write(&icon_path, dds(0x55)).unwrap();
    // A texture the game does not have yet: needs its own PATHC entry.
    fs::write(icon_path.with_file_name("brandnew.dds"), dds(0x77)).unwrap();
    write(
        &fx.sources.join("Radial/Radial/files/0000/ui/broken.dds"),
        "not a texture",
    );
    write(&fx.sources.join("Radial/Radial/manifest.json"), "{}");
    write_group(
        &fx.sources.join("Prebuilt/0042"),
        &[("ui/new.xml", "<new/>", 0x00)],
    );
}
