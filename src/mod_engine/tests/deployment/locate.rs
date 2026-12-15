//! Finding the game install and the ASI loader.

use crate::mod_engine::tests::fixture;
use crate::steam::{AsiLoader, GameStatus, locate};

/// The game install and the ASI loader are detected from the fixture.
#[test]
fn locate_detects_game_prefix_and_loader() {
    let fx = fixture();
    let info = locate::resolve(&fx.config);
    assert_eq!(locate::game_status(&info), GameStatus::Ready);
    assert_eq!(locate::detect_loader(&info), AsiLoader::Winmm);
    assert!(info.prefix_dir.is_some());
}
