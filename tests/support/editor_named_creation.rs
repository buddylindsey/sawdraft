//! Reuse real shell/editor input and welcome form receipts; never simulate New.
#![allow(dead_code, unused_imports)]
#[path = "close_project.rs"]
mod close;
use close::welcome as creation;
pub(crate) use close::{
    Scratch, enter, fixture, history, isolated, open, owned, paths, pending, primary_files,
    saved_width, size, type_width, until,
};
pub use creation::{click, edit, fill, settle};
use eframe::egui;
use sawdraft::{application::Session, persistence, ui::DesktopApp};
use std::path::Path;

pub fn request_new(ctx: &egui::Context, app: &mut DesktopApp) {
    click(ctx, app, "file.menu");
    click(ctx, app, "new");
    assert!(
        !app.widget_rects.contains_key("unsaved.cancel"),
        "New must use the shared gate instead of Save/Discard"
    );
}
pub fn form(ctx: &egui::Context, app: &mut DesktopApp) {
    until(
        ctx,
        app,
        "New must reuse the named creation form while retaining the active editor",
        |a, _| a.widget_rects.contains_key("new.create"),
    );
    assert!(app.editor().is_some(), "form must retain outgoing editor");
    for key in [
        "new.name",
        "new.folder",
        "new.browse",
        "new.create",
        "new.cancel",
    ] {
        let rect = app.widget_rects.get(key).expect("shared creation control");
        assert!(egui::Rect::from_min_size(egui::Pos2::ZERO, size()).contains_rect(*rect));
    }
}
pub fn activated(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    source: &Path,
    folder: &Path,
    name: &str,
) {
    let target = folder.join(format!("{name}.cabinet.json"));
    until(
        ctx,
        app,
        "named creation must activate only its published owned file",
        |a, _| {
            if let Some(e) = a.editor() {
                assert!(
                    e.session.path.is_some(),
                    "New must never activate an unnamed Session"
                );
                if e.session.path.as_deref() != Some(source) {
                    assert_eq!(e.session.path.as_deref(), Some(target.as_path()));
                    assert_eq!(
                        persistence::load_project(&target).unwrap(),
                        *e.session.project()
                    );
                    return true;
                }
            }
            false
        },
    );
    creation::created(app, name, &target);
    let accepted = app.editor().unwrap().session.project().clone();
    let bytes = std::fs::read(&target).unwrap();
    let recent_bytes = std::fs::read(history()).unwrap();
    let recent_rows: Vec<serde_json::Value> = serde_json::from_slice(&recent_bytes).unwrap();
    assert_eq!(
        recent_rows
            .iter()
            .filter(|row| row["path"].as_str() == target.to_str())
            .count(),
        1,
        "one recent row per creation"
    );
    for _ in 0..16 {
        creation::frame(ctx, app, vec![]);
    }
    assert_eq!(
        app.editor().unwrap().session.project(),
        &accepted,
        "stale outgoing frame corrupted new project"
    );
    assert_eq!(std::fs::read(&target).unwrap(), bytes);
    assert_eq!(
        std::fs::read(history()).unwrap(),
        recent_bytes,
        "idle frames must not record another activation"
    );
    assert!(
        !app.editor().unwrap().session.can_undo(),
        "new project must start with fresh Undo"
    );
    assert!(!app.editor().unwrap().session.can_redo());
    assert!(app.editor().unwrap().pending_transition().is_none());
    assert!(
        Session::open_owned(source).is_ok(),
        "successful activation releases outgoing ownership"
    );
    assert_eq!(paths()[0], target);
    assert_eq!(paths().iter().filter(|p| **p == target).count(), 1);
    assert_eq!(persistence::new_project_folder(), folder);
}
