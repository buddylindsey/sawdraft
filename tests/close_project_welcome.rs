#![cfg(feature = "gui")]
#[path = "support/close_project.rs"]
mod support;
use eframe::egui;
use sawdraft::{measure::Length, persistence};
use support::*;

#[test]
fn close_saves_active_width_and_recent_reopen_starts_fresh() {
    if isolated("close_saves_active_width_and_recent_reopen_starts_fresh") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("kitchen.json");
    let other = dir.file("other.json");
    fixture(&source);
    fixture(&other);
    let other_bytes = std::fs::read(&other).unwrap();
    let mut recents = sawdraft::ui::RecentProjects::load(history()).unwrap();
    recents.record_activation(&other, "Other").unwrap();
    let ctx = egui::Context::default();
    let mut app = open(&ctx, &source);
    for (inches, submit) in [(42, false), (44, true), (46, false)] {
        let old = app.editor().unwrap().session.instance_id();
        type_width(&ctx, &mut app, &inches.to_string());
        if submit {
            enter(&ctx, &mut app);
        }
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &source);
        saved_width(&source, inches);
        assert_eq!(
            primary_files(&dir.0),
            vec![source.clone(), other.clone()],
            "Close must not create any replacement project file"
        );
        let saved = persistence::load_project(&source).unwrap();
        assert_eq!(
            paths(),
            vec![source.clone(), other.clone()],
            "Welcome must retain shared history"
        );
        click(&ctx, &mut app, "welcome.recent.0");
        let editor = app.editor().expect("recent must reopen the closed project");
        assert_ne!(editor.session.instance_id(), old);
        assert_eq!(editor.session.project(), &saved);
        assert_eq!(
            editor.session.project().cabinet("base").unwrap().2.width,
            Length::whole(inches)
        );
        assert!(!editor.session.can_undo(), "Close ends the editing history");
        assert!(!editor.session.can_redo());
        assert!(!editor.session.dirty);
        owned(&source);
        for _ in 0..8 {
            frame(&ctx, &mut app, vec![]);
        }
        assert_eq!(
            app.editor().unwrap().session.project(),
            &saved,
            "outgoing draft must not leak after reopen"
        );
        assert_eq!(std::fs::read(&other).unwrap(), other_bytes);
    }
    // A clean Close also returns to the same no-document shell without rewriting.
    let bytes = std::fs::read(&source).unwrap();
    close(&ctx, &mut app);
    welcome(&ctx, &mut app, &source);
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
}
