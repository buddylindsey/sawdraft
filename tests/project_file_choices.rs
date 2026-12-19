#![cfg(feature = "gui")]
//! Expected counterpart to queue_open_project: queue_save_as_choice(Option<PathBuf>).
//! The GUI consumes the completed native chooser result on its next update; None
//! means Cancel. Native and injected results must use the same Session operation.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod ui_harness;
use eframe::egui::{self, Vec2};
use sawdraft::{persistence, ui::DesignerApp};
use support::*;

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}

#[test]
fn completed_save_as_choices_cancel_fail_and_succeed_without_stranding_current_work() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let target = dir.file("occupied.json");
    let destination = dir.file("new.json");
    seed(&source);
    seed(&target);
    let mut peer = Peer::new(&dir.0);
    ok(peer.open(&target));
    let mut app = DesignerApp::new(
        persistence::load_project(&source).unwrap(),
        Some(source.clone()),
    );
    rename(&mut app.session, "Keep this draft");
    let checkpoint = app.session.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    let source_bytes = std::fs::read(&source).unwrap();
    let target_bytes = std::fs::read(&target).unwrap();
    let before = app.session.project().clone();
    let identity = app.session.instance_id();
    let ctx = egui::Context::default();
    for choice in [
        None,
        Some(target.clone()),
        Some(dir.file("missing/new.json")),
    ] {
        app.queue_save_as_choice(choice);
        ui_harness::frame(&ctx, &mut app, vec![], Vec2::new(1600., 1000.));
        assert_eq!(app.session.project(), &before);
        assert_eq!(app.session.instance_id(), identity);
        assert_eq!(
            app.session.path.as_ref().unwrap().canonicalize().unwrap(),
            source
        );
        assert!(app.session.dirty);
        assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
        assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
        assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
        blocked(
            peer.open(&source),
            "Save As Cancel/failure must retain current ownership",
        );
    }
    app.queue_save_as_choice(Some(destination.clone()));
    ui_harness::frame(&ctx, &mut app, vec![], Vec2::new(1600., 1000.));
    assert_eq!(app.session.project(), &before);
    assert_eq!(
        app.session.path.as_ref().unwrap().canonicalize().unwrap(),
        destination
    );
    assert!(!app.session.dirty);
    assert_eq!(persistence::load_project(&destination).unwrap(), before);
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    ok(peer.open(&source));
    blocked(
        peer.open(&destination),
        "GUI Save As must acquire destination ownership",
    );
    drop(app);
    ok(peer.open(&destination));
    peer.quit();
}
