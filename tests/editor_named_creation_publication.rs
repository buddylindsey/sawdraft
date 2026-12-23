#![cfg(feature = "gui")]
//! Required dependency hook (not a replacement creation implementation):
//! DesktopApp::set_new_project_publisher(
//!     Box<dyn FnMut(&Project, &Path) -> Result<(), String>>).
//! Default to persistence::save_project. Pass the callback through the EXISTING
//! Session::create_owned_with_publisher after normal validation/collision checks.
//! It is scoped to creation, never outgoing autosave or arbitrary Session creation.
#[path = "support/editor_named_creation.rs"]
mod support;
use eframe::egui;
use sawdraft::{application::Session, persistence};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use support::*;

#[test]
fn new_publication_failure_retains_fields_and_owner_then_retries_once() {
    if isolated("new_publication_failure_retains_fields_and_owner_then_retries_once") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    fixture(&source);
    persistence::remember_project_folder(&dir.0).unwrap();
    let prefs = std::fs::read(persistence::app_preferences_path()).unwrap();
    let folder = dir.file("New folder");
    std::fs::create_dir(&folder).unwrap();
    let target = folder.join("Kitchen alternate.cabinet.json");
    let ctx = egui::Context::default();
    let mut app = open(&ctx, &source);
    let editor = app.editor_mut().unwrap();
    editor.set_autosave_clock(Box::new(|| Duration::ZERO));
    pending::set_width(editor, 42);
    let accepted = editor.session.project().clone();
    let identity = editor.session.instance_id();
    let recent = std::fs::read(history()).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let outgoing = source.clone();
    let outgoing_snapshot = accepted.clone();
    let destination = target.clone();
    app.set_new_project_publisher(Box::new(
        move |project: &sawdraft::model::Project, path: &std::path::Path| {
            assert_eq!(path, destination);
            assert_eq!(project.name, "Kitchen alternate");
            assert!(project.rooms[0].runs.is_empty());
            assert!(!path.exists());
            assert_eq!(
                persistence::load_project(&outgoing).unwrap(),
                outgoing_snapshot,
                "settle outgoing before publishing New"
            );
            owned(&outgoing);
            // The normal owned creation path must reserve the destination BEFORE I/O.
            assert!(
                Session::create_owned_with_publisher("competing", path, |_, _| panic!(
                    "New did not reserve destination"
                ))
                .is_err()
            );
            if count.fetch_add(1, Ordering::SeqCst) == 0 {
                Err("injected named publication failure".into())
            } else {
                persistence::save_project(project, path)
            }
        },
    ));
    request_new(&ctx, &mut app);
    form(&ctx, &mut app);
    fill(&ctx, &mut app, "Kitchen alternate", &folder);
    click(&ctx, &mut app, "new.create");
    until(
        &ctx,
        &mut app,
        "creation failure must be visible and retryable",
        |_, text| text.contains("injected named publication failure"),
    );
    let text = settle(&ctx, &mut app);
    assert!(text.contains("Kitchen alternate") && text.contains(folder.to_str().unwrap()));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "failure must not retry per frame"
    );
    assert!(!target.exists());
    let editor = app.editor().unwrap();
    assert_eq!(editor.session.instance_id(), identity);
    assert_eq!(editor.session.project(), &accepted);
    assert_eq!(editor.session.path.as_ref(), Some(&source));
    assert!(editor.session.can_undo());
    owned(&source);
    assert_eq!(
        std::fs::read(persistence::app_preferences_path()).unwrap(),
        prefs
    );
    assert_eq!(std::fs::read(history()).unwrap(), recent);
    // Prove the failed attempt released its target reservation, without creating a file.
    let probe = Session::create_owned_with_publisher("probe", &target, |_, _| {
        Err("reservation released".into())
    });
    assert_eq!(probe.err().unwrap(), "reservation released");
    click(&ctx, &mut app, "new.create");
    activated(&ctx, &mut app, &source, &folder, "Kitchen alternate");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    saved_width(&source, 42);
}
