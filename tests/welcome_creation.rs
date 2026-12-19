#![cfg(feature = "gui")]
//! #17: use the actual form, Session ownership and isolated on-disk preferences.
//! Form instrumentation: welcome.new, new.name, new.folder (editable path),
//! new.create, new.cancel; new.browse is covered separately with a native hook.
#[path = "support/welcome_creation.rs"]
mod support;
use eframe::egui;
use sawdraft::{application::Session, persistence, ui::DesktopApp};
use support::*;

#[test]
fn first_use_documents_suggestion_creates_kitchen_and_reloads_owned_file() {
    if isolated("first_use_documents_suggestion_creates_kitchen_and_reloads_owned_file") {
        return;
    }
    let folder = default_folder();
    assert!(
        !folder.exists(),
        "exercise automatic first-use folder creation"
    );
    let ctx = egui::Context::default();
    let mut app = DesktopApp::new();
    let text = begin(&ctx, &mut app);
    assert!(
        text.contains(folder.to_str().unwrap()),
        "first suggestion must use platform Documents/SawDraft Projects: {text}"
    );
    edit(&ctx, &mut app, "new.name", "Kitchen");
    assert!(!folder.join("Kitchen.cabinet.json").exists());
    click(&ctx, &mut app, "new.create");
    let path = folder.join("Kitchen.cabinet.json");
    created(&app, "Kitchen", &path);
    assert!(!app.widget_rects.contains_key("welcome.new"));
    drop(app); // Release ownership before independent reload.
    reload(&path, "Kitchen");
}

#[test]
fn invalid_name_keeps_form_and_successful_folder_until_corrected() {
    if isolated("invalid_name_keeps_form_and_successful_folder_until_corrected") {
        return;
    }
    let dir = Scratch::new();
    let previous = dir.file("Successful");
    std::fs::create_dir(&previous).unwrap();
    let mut app = DesktopApp::new();
    create(
        &egui::Context::default(),
        &mut app,
        "Kitchen",
        &previous,
        "Kitchen.cabinet.json",
    );
    drop(app);
    for invalid in ["", "   "] {
        let attempt = Scratch::new();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::new();
        begin(&ctx, &mut app);
        fill(&ctx, &mut app, invalid, &attempt.0);
        let text = click(&ctx, &mut app, "new.create");
        assert!(
            app.editor().is_none(),
            "blank names must not activate editor"
        );
        assert!(app.widget_rects.contains_key("new.name"));
        assert!(
            text.contains(attempt.0.to_str().unwrap()),
            "retain chosen folder: {text}"
        );
        assert!(
            text.to_lowercase().contains("name")
                && ["enter", "required", "empty", "blank", "provide"]
                    .iter()
                    .any(|w| text.to_lowercase().contains(w)),
            "actionable name feedback required: {text}"
        );
        assert_eq!(
            std::fs::read_dir(&attempt.0).unwrap().count(),
            0,
            "invalid name published files"
        );
        suggestion_after_restart(&previous);
        edit(&ctx, &mut app, "new.name", "Kitchen / sink: west");
        click(&ctx, &mut app, "new.create");
        // Independently specified existing project_filename convention, not a copy
        // of the implementation's returned path or a new filename algorithm.
        let path = attempt.file("Kitchen - sink- west.cabinet.json");
        created(&app, "Kitchen / sink: west", &path);
        drop(app);
        reload(&path, "Kitchen / sink: west");
        suggestion_after_restart(&attempt.0);
        // Restore last-successful folder through another actual successful creation.
        let mut app = DesktopApp::new();
        create(
            &egui::Context::default(),
            &mut app,
            "Reset",
            &previous,
            "Reset.cabinet.json",
        );
        drop(app);
        std::fs::remove_file(previous.join("Reset.cabinet.json")).unwrap();
    }
}

#[test]
fn collision_and_write_failure_retain_values_and_history_then_allow_retry() {
    if isolated("collision_and_write_failure_retain_values_and_history_then_allow_retry") {
        return;
    }
    let dir = Scratch::new();
    let previous = dir.file("Successful");
    std::fs::create_dir(&previous).unwrap();
    let mut app = DesktopApp::new();
    create(
        &egui::Context::default(),
        &mut app,
        "Kitchen",
        &previous,
        "Kitchen.cabinet.json",
    );
    drop(app);
    for mode in ["collision", "owned collision", "write failure"] {
        let attempt = Scratch::new();
        let folder = if mode == "write failure" {
            attempt.file("blocked-folder")
        } else {
            attempt.0.clone()
        };
        let path = folder.join("Bath.cabinet.json");
        let original = b"Preserve somebody else's destination bytes\n";
        let owner = if mode == "owned collision" {
            Some(Session::create_owned("Existing Bath", &path).unwrap())
        } else {
            None
        };
        if mode == "collision" {
            std::fs::write(&path, original).unwrap();
        }
        if mode == "write failure" {
            std::fs::write(&folder, original).unwrap();
        }
        let preserved = if mode == "write failure" {
            &folder
        } else {
            &path
        };
        let bytes = std::fs::read(preserved).unwrap();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::new();
        begin(&ctx, &mut app);
        fill(&ctx, &mut app, "Bath", &folder);
        let text = click(&ctx, &mut app, "new.create");
        assert!(app.editor().is_none(), "{mode} activated editor");
        assert!(
            text.contains("Bath") && text.contains(folder.to_str().unwrap()),
            "{mode} discarded entered values: {text}"
        );
        assert!(app.widget_rects.contains_key("new.create"));
        let lower = text.to_lowercase();
        let words: &[&str] = match mode {
            "collision" => &["exists", "another", "different"],
            "owned collision" => &["already open", "another", "different"],
            _ => &[
                "could not",
                "couldn't",
                "cannot",
                "failed",
                "not a directory",
                "not writable",
                "error",
            ],
        };
        assert!(
            words.iter().any(|w| lower.contains(w)),
            "explain {mode} and permit correction: {text}"
        );
        assert_eq!(std::fs::read(preserved).unwrap(), bytes);
        assert!(!persistence::recovery_path(&path).exists());
        suggestion_after_restart(&previous);
        if let Some(owner) = &owner {
            assert_eq!(owner.project().name, "Existing Bath");
            assert!(
                Session::open_owned(&path).is_err(),
                "failed New released existing owner"
            );
        }
        // Fix only the failed condition and retry the retained form.
        if mode == "write failure" {
            std::fs::remove_file(&folder).unwrap();
            std::fs::create_dir(&folder).unwrap();
        } else {
            edit(&ctx, &mut app, "new.name", "Bath retry");
        }
        click(&ctx, &mut app, "new.create");
        let (name, filename) = if mode == "write failure" {
            ("Bath", "Bath.cabinet.json")
        } else {
            ("Bath retry", "Bath retry.cabinet.json")
        };
        let retry = folder.join(filename);
        created(&app, name, &retry);
        if mode != "write failure" {
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        drop(app);
        drop(owner);
        reload(&retry, name);
        suggestion_after_restart(&folder);
        let mut reset = DesktopApp::new();
        create(
            &egui::Context::default(),
            &mut reset,
            "Reset",
            &previous,
            "Reset.cabinet.json",
        );
        drop(reset);
        std::fs::remove_file(previous.join("Reset.cabinet.json")).unwrap();
    }
}

#[test]
#[ignore = "fresh-process preference reader, invoked only by acceptance tests"]
fn folder_suggestion_worker() {
    suggestion_worker();
}
