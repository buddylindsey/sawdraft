#![cfg(feature = "gui")]
//! Launch integration seam required by #112:
//! DesktopApp::with_startup_path(Option<PathBuf>) -> DesktopApp.
//! Production ordinary GUI launch must use this host; demo/capture stay explicit.
//! Opening may be eager or happen on the first frame, but must be consumed once.
#[path = "support/close_project.rs"]
mod support;

use eframe::egui;
use sawdraft::{application::Session, measure::Length, persistence, ui::DesktopApp};
use std::{path::Path, time::Duration};
use support::*;

fn assert_welcome(ctx: &egui::Context, app: &mut DesktopApp) -> String {
    let text = settle(ctx, app);
    assert!(
        app.editor().is_none(),
        "failed launch must not accept a placeholder"
    );
    assert!(text.contains("Welcome"), "{text}");
    for key in ["welcome.new", "welcome.open"] {
        assert!(
            egui::Rect::from_min_size(egui::Pos2::ZERO, size())
                .contains_rect(app.widget_rects[key]),
            "clipped {key}"
        );
    }
    assert!(!persistence::unsaved_project_path().exists());
    text
}

fn choose(ctx: &egui::Context, app: &mut DesktopApp, path: &Path) {
    let path = path.to_owned();
    app.set_open_picker(Box::new(move || Some(path.clone())));
    click(ctx, app, "welcome.open");
    assert!(app.editor().is_some(), "Open must remain usable");
}

#[test]
fn absent_launch_path_stays_on_welcome_without_creating_a_document() {
    if isolated("absent_launch_path_stays_on_welcome_without_creating_a_document") {
        return;
    }
    let ctx = egui::Context::default();
    let mut app = DesktopApp::with_startup_path(None);
    for _ in 0..8 {
        assert_welcome(&ctx, &mut app);
    }
    assert!(paths().is_empty());
    click(&ctx, &mut app, "welcome.new");
    assert!(
        app.widget_rects.contains_key("new.name"),
        "New must remain usable"
    );
    assert!(app.editor().is_none());
}

#[test]
fn launched_editor_keeps_identity_edits_and_owned_close_reopen() {
    if isolated("launched_editor_keeps_identity_edits_and_owned_close_reopen") {
        return;
    }
    for name in ["My House.cabinet", "My House.cabinet.json", "My House.json"] {
        let dir = Scratch::new();
        let path = dir.file(name);
        let expected = fixture(&path);
        assert_eq!(expected.cabinet("base").unwrap().2.width, Length::whole(36));
        let original = std::fs::read(&path).unwrap();
        let backup = dir.file(&format!("{name}.bak1"));
        let recovery = persistence::recovery_path(&path);
        std::fs::write(&backup, b"older protected backup").unwrap();
        std::fs::write(&recovery, b"retired recovery sidecar").unwrap();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::with_startup_path(Some(path.clone()));
        settle(&ctx, &mut app);
        let editor = app
            .editor_mut()
            .expect("launch must immediately open its requested editor");
        editor.set_autosave_clock(Box::new(|| Duration::ZERO));
        assert_eq!(editor.session.project(), &expected);
        assert_eq!(editor.session.path.as_deref(), Some(path.as_path()));
        assert!(!editor.session.dirty);
        let identity = editor.session.instance_id();
        owned(&path);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            original,
            "viewing must not rewrite source"
        );
        assert_eq!(std::fs::read(&backup).unwrap(), b"older protected backup");
        assert_eq!(
            std::fs::read(&recovery).unwrap(),
            b"retired recovery sidecar"
        );
        assert_eq!(paths().iter().filter(|p| **p == path).count(), 1);
        let history_before = std::fs::read(history()).unwrap();
        type_width(&ctx, &mut app, "42");
        enter(&ctx, &mut app);
        for _ in 0..12 {
            frame(&ctx, &mut app, vec![]);
            let session = &app.editor().unwrap().session;
            assert_eq!(
                session.instance_id(),
                identity,
                "repaint reopened launch request"
            );
            assert_eq!(
                session.project().cabinet("base").unwrap().2.width,
                Length::whole(42)
            );
            owned(&path);
        }
        assert_eq!(
            std::fs::read(history()).unwrap(),
            history_before,
            "repaints are not activations"
        );
        // Removing a recent is stronger than deduplication: idle must not restore it.
        sawdraft::ui::RecentProjects::load(history())
            .unwrap()
            .remove(&path)
            .unwrap();
        settle(&ctx, &mut app);
        assert!(
            !paths().contains(&path),
            "launch replay restored a removed recent"
        );
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &path);
        saved_width(&path, 42);
        for _ in 0..8 {
            assert_welcome(&ctx, &mut app);
        }
        choose(&ctx, &mut app, &path);
        let reopened = &mut app.editor_mut().unwrap().session;
        assert_ne!(reopened.instance_id(), identity);
        assert_eq!(
            reopened.project().cabinet("base").unwrap().2.width,
            Length::whole(42)
        );
        let before_undo = reopened.project().clone();
        reopened.undo();
        assert_eq!(
            reopened.project(),
            &before_undo,
            "reopen must have fresh design history"
        );
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &path);
    }
}

#[test]
fn rejected_launch_preserves_protected_files_and_welcome_actions() {
    if isolated("rejected_launch_preserves_protected_files_and_welcome_actions") {
        return;
    }
    for kind in ["missing", "malformed", "unsupported", "unreadable"] {
        let dir = Scratch::new();
        let good = dir.file("Good House.cabinet");
        fixture(&good);
        let path = dir.file(&format!("{kind}.cabinet"));
        match kind {
            "missing" => {}
            "malformed" => std::fs::write(&path, b"{broken JSON").unwrap(),
            "unsupported" => {
                let mut value =
                    serde_json::to_value(persistence::load_project(&good).unwrap()).unwrap();
                value["format_version"] = 999.into();
                std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            // A directory cannot be read as project bytes, even under elevated CI.
            "unreadable" => std::fs::create_dir(&path).unwrap(),
            _ => unreachable!(),
        }
        let before = std::fs::read(&path).ok();
        let backup = path.with_file_name(format!("{kind}.cabinet.bak1"));
        let recovery = persistence::recovery_path(&path);
        std::fs::write(&backup, b"protected backup").unwrap();
        std::fs::write(&recovery, b"protected recovery").unwrap();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::with_startup_path(Some(path.clone()));
        for _ in 0..4 {
            let text = assert_welcome(&ctx, &mut app);
            assert!(
                text.contains("Could not open project"),
                "readable launch failure required: {text}"
            );
            assert!(!app.widget_rects.contains_key("ownership.copy"));
        }
        assert_eq!(std::fs::read(&path).ok(), before);
        assert_eq!(
            path.exists(),
            kind != "missing",
            "missing launch is not named New"
        );
        assert_eq!(std::fs::read(&backup).unwrap(), b"protected backup");
        assert_eq!(std::fs::read(&recovery).unwrap(), b"protected recovery");
        assert!(!paths().contains(&path));
        click(&ctx, &mut app, "welcome.new");
        assert!(app.widget_rects.contains_key("new.name"));
        click(&ctx, &mut app, "new.cancel");
        choose(&ctx, &mut app, &good);
        assert_eq!(
            app.editor().unwrap().session.path.as_deref(),
            Some(good.as_path())
        );
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &good);
    }
}

#[test]
fn launch_lock_conflict_uses_existing_copy_cancel_flow_once() {
    if isolated("launch_lock_conflict_uses_existing_copy_cancel_flow_once") {
        return;
    }
    let dir = Scratch::new();
    let path = dir.file("My House.cabinet");
    fixture(&path);
    let original = std::fs::read(&path).unwrap();
    let owner = Session::open_owned(&path).unwrap();
    let ctx = egui::Context::default();
    let mut app = DesktopApp::with_startup_path(Some(path.clone()));
    let text = settle(&ctx, &mut app);
    assert!(app.editor().is_none());
    assert!(text.contains("Project already open"), "{text}");
    assert!(text.contains("last saved snapshot"), "{text}");
    for key in ["ownership.copy", "ownership.cancel"] {
        assert!(
            egui::Rect::from_min_size(egui::Pos2::ZERO, size())
                .contains_rect(app.widget_rects[key])
        );
    }
    click(&ctx, &mut app, "ownership.cancel");
    for _ in 0..8 {
        assert_welcome(&ctx, &mut app);
        assert!(
            !app.widget_rects.contains_key("ownership.copy"),
            "cancelled launch must not retry every frame"
        );
    }
    assert!(!paths().contains(&path));
    assert_eq!(std::fs::read(&path).unwrap(), original);
    owned(&path);
    drop(owner);
    choose(&ctx, &mut app, &path);
    owned(&path);
    close(&ctx, &mut app);
    welcome(&ctx, &mut app, &path);
}
