#![cfg(feature = "gui")]

use sawdraft::{application::Session, defaults, ui::DesignerApp};

#[test]
fn named_new_startup_preserves_design_and_owns_destination_before_first_save() {
    let dir = std::env::temp_dir().join(format!("sawdraft-startup-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("new.json");
    let project = defaults::demo_project();
    let mut app = DesignerApp::new(project.clone(), Some(path.clone()));
    assert_eq!(app.session.project(), &project);
    assert!(!path.exists(), "startup must not silently save the design");
    let mut other = Session::new(defaults::empty_project());
    assert!(other.save_as(&path).unwrap_err().contains("already open"));
    app.session.save().unwrap();
    drop(app);
    other.open(&path).unwrap();
    assert_eq!(other.project(), &project);
    drop(other);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn existing_startup_reads_saved_snapshot_after_acquiring_ownership() {
    let dir = std::env::temp_dir().join(format!("sawdraft-startup-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("saved.json");
    let mut saved = defaults::empty_project();
    saved.name = "Latest saved snapshot".into();
    Session::new(saved.clone()).save_as(&path).unwrap();
    let app = DesignerApp::new(defaults::demo_project(), Some(path));
    assert_eq!(app.session.project(), &saved);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}
