//! Renders key screens to PNG for visual review (ignored by default; needs a
//! GPU adapter). `PYLUNE_SHOTS=<dir> cargo test screens -- --ignored`.

mod gallery;

use crate::config::paths::DataPaths;
use crate::config::prefs::Theme;
use crate::mod_engine::tests::Fixture;
use crate::ui::PailuneApp;
use egui_kittest::Harness;
use std::path::PathBuf;

/// A JSON mod like the first in-game test.
const ARROWS: &str = r#"{"modinfo": {"title": "Arrow Stacks"}, "patches": [{
  "game_file": "gamedata/binarystaticinfo__/bin/iteminfo.staticinfobody", "changes": [
    {"entry": "Arrow", "rel_offset": 1, "original": "6400000000000000",
     "patched": "e703000000000000", "label": "Arrow max stack 100 -> 999"},
    {"entry": "Pyeonjeon_Arrow", "rel_offset": 1, "original": "6400000000000000",
     "patched": "e703000000000000", "label": "Pyeonjeon_Arrow max stack 100 -> 999"}]}]}"#;

/// A harness that renders the app at the window size, in the given theme.
fn harness(fx: &Fixture, theme: Theme) -> Harness<'static, PailuneApp> {
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    let mut config = fx.config.clone();
    config.ui.theme = theme;
    Harness::builder()
        .with_size([1200.0, 760.0])
        .with_theme(match theme {
            Theme::Light => eframe::egui::Theme::Light,
            _ => eframe::egui::Theme::Dark,
        })
        .wgpu()
        .build_eframe(move |cc| {
            let conn = crate::db::open(&paths.database).unwrap();
            PailuneApp::new(cc, paths, config, conn, None)
        })
}

/// Renders four frames and saves the image as `<name>.png` in the screenshot folder.
fn shoot(harness: &mut Harness<'static, PailuneApp>, name: &str) {
    let dir = std::env::var_os("PYLUNE_SHOTS")
        .map_or_else(|| PathBuf::from("target/screens"), PathBuf::from);
    std::fs::create_dir_all(&dir).unwrap();
    harness.run_steps(4);
    let image = harness.render().expect("render");
    image.save(dir.join(format!("{name}.png"))).unwrap();
}
