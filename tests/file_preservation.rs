use sawdraft::{application::Session, defaults, persistence};
use std::path::PathBuf;
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!("sawdraft-files-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&p).unwrap();
    p
}
#[test]
fn unchanged_saves_do_not_rotate_away_distinct_history() {
    let dir = temp();
    let path = dir.join("Project.cabinet.json");
    let mut s = Session::new(defaults::empty_project());
    s.save_as(&path).unwrap();
    let a = std::fs::read(&path).unwrap();
    let mut b = s.project().clone();
    b.name = "Next saved design".into();
    s.apply(s.preview_project(b)).unwrap();
    s.save().unwrap();
    for _ in 0..10 {
        s.save().unwrap();
    }
    assert!(
        std::fs::read(dir.join("Project.cabinet.json.bak1")).unwrap() == a,
        "Unchanged saves must preserve the previous distinct version"
    );
    assert!(!dir.join("Project.cabinet.json.bak2").exists());
    let saved = std::fs::read(&path).unwrap();
    let mut c = s.project().clone();
    c.name = "Third saved design".into();
    s.apply(s.preview_project(c)).unwrap();
    s.save().unwrap();
    assert_eq!(
        std::fs::read(dir.join("Project.cabinet.json.bak1")).unwrap(),
        saved
    );
    assert_eq!(
        std::fs::read(dir.join("Project.cabinet.json.bak2")).unwrap(),
        a
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn rejected_save_and_failed_open_preserve_deliberate_file_recovery_and_active_work() {
    let dir = temp();
    let path = dir.join("Project.cabinet.json");
    let mut s = Session::new(defaults::empty_project());
    s.save_as(&path).unwrap();
    let saved = std::fs::read(&path).unwrap();
    let mut p = s.project().clone();
    p.name = "Unsaved work".into();
    s.apply(s.preview_project(p)).unwrap();
    let sidecar = s.save_recovery().unwrap().unwrap();
    let checkpoint = std::fs::read(&sidecar).unwrap();
    let work = s.project().clone();
    let mut invalid = work.clone();
    invalid.materials[0].thickness = sawdraft::measure::Length::ZERO;
    assert!(persistence::save_project(&invalid, &path).is_err());
    assert!(std::fs::read(&path).unwrap() == saved);
    assert!(std::fs::read(&sidecar).unwrap() == checkpoint);
    let broken = dir.join("Truncated.cabinet.json");
    std::fs::write(&broken, b"{\"format\":").unwrap();
    assert!(s.open(&broken).is_err());
    assert_eq!(*s.project(), work);
    assert!(s.dirty);
    assert_eq!(s.path, Some(path.clone()));
    assert!(std::fs::read(&sidecar).unwrap() == checkpoint);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn backup_creation_failure_does_not_replace_the_last_deliberate_file() {
    let dir = temp();
    let path = dir.join("Project.cabinet.json");
    let mut s = Session::new(defaults::empty_project());
    s.save_as(&path).unwrap();
    let saved = std::fs::read(&path).unwrap();
    std::fs::create_dir(dir.join("Project.cabinet.json.bak1")).unwrap();
    let mut p = s.project().clone();
    p.name = "Still in memory".into();
    s.apply(s.preview_project(p)).unwrap();
    assert!(s.save().is_err());
    assert!(s.dirty);
    assert!(std::fs::read(&path).unwrap() == saved);
    assert_eq!(s.project().name, "Still in memory");
    assert!(
        !std::fs::read_dir(&dir).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp"))
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[cfg(unix)]
#[test]
fn saving_through_a_symbolic_link_updates_the_actual_document_and_keeps_the_link() {
    let dir = temp();
    let path = dir.join("Project.cabinet.json");
    let alias = dir.join("Current.cabinet.json");
    let mut s = Session::new(defaults::empty_project());
    s.save_as(&path).unwrap();
    std::os::unix::fs::symlink(&path, &alias).unwrap();
    let mut p = s.project().clone();
    p.name = "Saved through alias".into();
    s.apply(s.preview_project(p)).unwrap();
    s.save_as(&alias).unwrap();
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink(),
        "Save must not replace a symlink with an unrelated regular file"
    );
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Saved through alias"
    );
    assert_eq!(s.path, Some(path.canonicalize().unwrap()));
    std::fs::remove_dir_all(dir).unwrap();
}
