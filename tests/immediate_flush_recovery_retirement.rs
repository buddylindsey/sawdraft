//! Integration of immediate flush (#28) with recovery retirement (#30).
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{
    application::{
        Session,
        autosave::{Autosave, SaveStatus},
    },
    defaults, persistence,
};
use support::{Scratch, rename};

#[test]
fn immediate_flush_keeps_untitled_work_pending_without_creating_files() {
    const CASE: &str = "immediate_flush_keeps_untitled_work_pending_without_creating_files";
    if std::env::var("SAWDRAFT_FLUSH_RETIREMENT_CASE").as_deref() != Ok(CASE) {
        let dir = Scratch::new();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", CASE, "--nocapture"])
            .env("SAWDRAFT_FLUSH_RETIREMENT_CASE", CASE)
            .env("XDG_STATE_HOME", &dir.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let mut session = Session::new(defaults::empty_project());
    rename(&mut session, "Unsaved accepted work");
    let base = session.recovery_base();
    let sidecar = persistence::recovery_path(&base);
    let mut driver = Autosave::new();
    for _ in 0..3 {
        assert!(driver.flush(&session).is_none());
        assert_eq!(driver.status(&session), SaveStatus::Pending);
        assert!(session.dirty && session.path.is_none() && session.can_undo());
        assert_eq!(session.project().name, "Unsaved accepted work");
        assert!(!base.exists());
        assert!(!sidecar.exists());
    }
    std::fs::create_dir_all(base.parent().unwrap()).unwrap();
    persistence::save_recovery(session.project(), &base).unwrap();
    let legacy = std::fs::read(&sidecar).unwrap();
    session.discover_recovery().unwrap();
    rename(&mut session, "Newer accepted work");
    assert!(driver.flush(&session).is_none());
    assert_eq!(driver.status(&session), SaveStatus::Pending);
    assert_eq!(std::fs::read(&sidecar).unwrap(), legacy);
    assert!(!base.exists());
    assert_eq!(session.project().name, "Newer accepted work");
}

#[test]
fn immediate_flush_publishes_latest_named_state_without_touching_legacy_recovery() {
    let dir = Scratch::new();
    let path = dir.file("primary.json");
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&path).unwrap();
    persistence::save_recovery(session.project(), &path).unwrap();
    session.discover_recovery().unwrap();
    let sidecar = persistence::recovery_path(&path);
    let legacy = std::fs::read(&sidecar).unwrap();
    let mut driver = Autosave::new();
    rename(&mut session, "First accepted snapshot");
    let first = driver.flush(&session).unwrap();
    rename(&mut session, "Latest accepted snapshot");
    assert!(driver.flush(&session).is_none());
    assert_eq!(driver.status(&session), SaveStatus::Saving);
    let result = first.write();
    assert!(result.is_ok());
    driver.complete(&mut session, first, result);
    assert_eq!(driver.status(&session), SaveStatus::Pending);
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "First accepted snapshot"
    );
    assert_eq!(std::fs::read(&sidecar).unwrap(), legacy);
    let latest = driver.flush(&session).unwrap();
    let result = latest.write();
    assert!(result.is_ok());
    driver.complete(&mut session, latest, result);
    assert_eq!(driver.status(&session), SaveStatus::Saved);
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Latest accepted snapshot"
    );
    assert_eq!(std::fs::read(&sidecar).unwrap(), legacy);
    assert!(session.can_undo());
}
