#![cfg(feature = "gui")]
//! Expected new shared preference path operation:
//! persistence::app_preferences_path() -> PathBuf, used by DesktopApp creation.
//! Store a JSON object there and preserve unrelated/unknown keys when remembering
//! the last successful folder. This file stays separate so the other form tests
//! compile and fail at the actual missing welcome control before the API exists.
#[path = "support/welcome_creation.rs"]
mod support;
use eframe::egui;
use sawdraft::{application::Session, persistence, ui::DesktopApp};
use support::*;

#[test]
fn successful_folder_survives_restart_and_preserves_other_preferences() {
    if isolated("successful_folder_survives_restart_and_preserves_other_preferences") {
        return;
    }
    let dir = Scratch::new();
    // Existing app-local recent metadata is an unrelated preference that New must retain.
    let keep = dir.file("Keep.cabinet.json");
    drop(Session::create_owned("Keep history", &keep).unwrap());
    let history = persistence::unsaved_project_path().with_file_name("recent-projects.json");
    std::fs::create_dir_all(history.parent().unwrap()).unwrap();
    let old = serde_json::json!({"path": keep, "name": "Keep history", "opened": 12345});
    std::fs::write(&history, serde_json::to_vec(&vec![old.clone()]).unwrap()).unwrap();
    // New shared app-local path operation, used by the GUI too. Seed unknown
    // top-level and nested preferences to catch whole-file replacement on success.
    let preferences = persistence::app_preferences_path();
    assert_ne!(
        preferences, history,
        "creation preferences must not replace the recent-history array"
    );
    std::fs::create_dir_all(preferences.parent().unwrap()).unwrap();
    let unrelated = serde_json::json!({"theme": "custom-test-theme", "export": {"units": "mm", "options": [1, true, "keep"]}});
    std::fs::write(&preferences, serde_json::to_vec(&unrelated).unwrap()).unwrap();
    let ctx = egui::Context::default();
    let mut app = DesktopApp::new();
    create(
        &ctx,
        &mut app,
        "Kitchen",
        &default_folder(),
        "Kitchen.cabinet.json",
    );
    drop(app);
    suggestion_after_restart(&default_folder());
    let bath_folder = dir.file("Other folder");
    std::fs::create_dir(&bath_folder).unwrap();
    let mut app = DesktopApp::new();
    let path = create(
        &egui::Context::default(),
        &mut app,
        "Bath",
        &bath_folder,
        "Bath.cabinet.json",
    );
    drop(app);
    reload(&path, "Bath");
    suggestion_after_restart(&bath_folder);
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&preferences).unwrap()).unwrap();
    assert_eq!(
        saved["theme"], unrelated["theme"],
        "New replaced an unrelated preference"
    );
    assert_eq!(
        saved["export"], unrelated["export"],
        "New replaced unrelated nested preferences"
    );
    assert!(
        !preferences.starts_with(&bath_folder),
        "preferences belong in app-local storage, not beside projects"
    );
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(&std::fs::read(history).unwrap()).unwrap();
    assert!(
        entries.contains(&old),
        "creation erased or changed unrelated recent metadata: {entries:?}"
    );
}

#[test]
#[ignore = "fresh-process preference reader, invoked only by acceptance tests"]
fn folder_suggestion_worker() {
    suggestion_worker();
}
