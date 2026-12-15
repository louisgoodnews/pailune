//! Nexus `nxm://` links and collection installs, driven through the spool
//! folder the browser extension writes to.

use super::{app, settle};
use crate::mod_engine::tests::{Fixture, fixture};
use crate::nexus::collection::{Collection, Member};
use crate::ui::{Action, Level, NexusAction, PailuneApp};
use std::fs;
use std::time::{Duration, Instant};

/// Runs the next poll as if a second had passed (process scan, spool).
fn tick(app: &mut PailuneApp) {
    app.last_poll = Instant::now() - Duration::from_secs(2);
    app.poll();
}

/// Keyless links are ignored, and collection members install without the dialog.
#[test]
fn nxm_links_need_a_key_and_collection_members_skip_the_dialog() {
    let fx = fixture();
    let mut app = app(&fx);
    let spool =
        |name: &str, url: &str| fs::write(app_spool(&fx).join(format!("{name}.req")), url).unwrap();
    spool("1", "nxm://crimsondesert/mods/7/files/70");
    tick(&mut app);
    assert!(
        app.nexus.incoming.is_empty() && app.status.level == Level::Error,
        "keyless link ignored"
    );
    spool(
        "2",
        "nxm://crimsondesert/mods/7/files/70?key=abc&expires=9999999999",
    );
    tick(&mut app);
    assert_eq!(app.nexus.incoming.len(), 1, "waits for confirmation");
    app.dispatch(Action::Nexus(NexusAction::RejectIncoming(0)));
    assert!(app.nexus.incoming.is_empty());

    // A free account installs a collection: nothing downloads, members wait.
    let member = Member {
        position: 0,
        mod_id: 8,
        file_id: 80,
        optional: false,
        selected: true,
        title: "M".into(),
        size: 1,
        mod_name: None,
    };
    app.nexus.preview = Some(Collection {
        slug: "abc".into(),
        name: "Test".into(),
        revision: 1,
        members: vec![member],
    });
    app.dispatch(Action::Nexus(NexusAction::InstallCollection));
    assert_eq!(app.status.level, Level::Warning, "{:?}", app.status);
    assert_eq!(app.nexus.collections.len(), 1);
    spool(
        "3",
        "nxm://crimsondesert/mods/8/files/80?key=abc&expires=9999999999",
    );
    tick(&mut app);
    assert!(
        app.nexus.incoming.is_empty(),
        "the member was chosen already"
    );
    let download = app.jobs.iter().any(|j| matches!(&j.kind, crate::jobs::JobKind::Download(d) if d.collection.as_deref() == Some("abc")));
    assert!(download);
    settle(&mut app);
    app.dispatch(Action::Nexus(NexusAction::UninstallCollection(
        "abc".into(),
    )));
    assert!(app.nexus.collections.is_empty());
}

/// The spool folder the browser extension writes link requests into.
fn app_spool(fx: &Fixture) -> std::path::PathBuf {
    let spool = fx.staging.parent().unwrap().join("spool");
    fs::create_dir_all(&spool).unwrap();
    spool
}
