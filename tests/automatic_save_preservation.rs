//! Rollout boundaries in addition to the locked autosave contract tests.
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
use std::time::Duration;
use support::{Scratch, rename};

fn flush(driver: &mut Autosave, session: &mut Session, tick: u64) {
    let job = driver.check(session, Duration::from_secs(tick)).unwrap();
    let result = job.write();
    driver.complete(session, job, result);
    assert_eq!(driver.status(session), SaveStatus::Saved);
}

#[test]
fn successful_primary_autosave_retires_observed_old_checkpoint_without_stale_offer() {
    let dir = Scratch::new();
    let path = dir.file("primary.json");
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&path).unwrap();
    rename(&mut session, "Old checkpoint");
    let checkpoint = session.save_recovery().unwrap().unwrap();
    rename(&mut session, "Later accepted primary");
    let mut driver = Autosave::new();
    flush(&mut driver, &mut session, 1);
    assert!(!checkpoint.exists());
    rename(&mut session, "Even later primary");
    flush(&mut driver, &mut session, 2);
    let expected = session.project().clone();
    drop(session);
    let mut reopened = Session::new(defaults::empty_project());
    reopened.open(&path).unwrap();
    assert_eq!(*reopened.project(), expected);
    assert!(reopened.discover_recovery().unwrap().is_none());
}

#[test]
fn external_checkpoint_replacement_is_kept_with_warning_after_successful_primary_write() {
    let dir = Scratch::new();
    let path = dir.file("primary.json");
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&path).unwrap();
    rename(&mut session, "Observed checkpoint");
    let checkpoint = session.save_recovery().unwrap().unwrap();
    rename(&mut session, "Captured primary");
    let mut driver = Autosave::new();
    let job = driver.check(&session, Duration::from_secs(1)).unwrap();
    let mut external = session.project().clone();
    external.name = "External replacement after capture".into();
    persistence::save_project(&external, &checkpoint).unwrap();
    let before = std::fs::read(&checkpoint).unwrap();
    let result = job.write();
    assert!(
        result.is_ok(),
        "cleanup failure is not a primary write failure"
    );
    driver.complete(&mut session, job, result);
    assert_eq!(driver.status(&session), SaveStatus::Saved);
    assert!(
        session
            .save_warning()
            .unwrap()
            .contains("changed and was kept")
    );
    assert_eq!(std::fs::read(&checkpoint).unwrap(), before);
    assert_eq!(
        persistence::load_project(&path).unwrap(),
        *session.project()
    );
}

#[test]
fn old_binding_completion_does_not_clean_new_documents_checkpoint() {
    let dir = Scratch::new();
    let mut old = Session::new(defaults::empty_project());
    old.save_as(&dir.file("old.json")).unwrap();
    rename(&mut old, "Old");
    old.save_recovery().unwrap();
    let mut driver = Autosave::new();
    let job = driver.check(&old, Duration::from_secs(1)).unwrap();
    let mut current = Session::new(old.project().clone());
    current.save_as(&dir.file("new.json")).unwrap();
    rename(&mut current, "Current document");
    let checkpoint = current.save_recovery().unwrap().unwrap();
    let bytes = std::fs::read(&checkpoint).unwrap();
    let result = job.write();
    driver.complete(&mut current, job, result);
    assert!(current.dirty);
    assert_eq!(std::fs::read(checkpoint).unwrap(), bytes);
}

#[test]
fn owned_capture_requires_no_destination_metadata_before_worker_dispatch() {
    let dir = Scratch::new();
    let folder = dir.file("storage");
    std::fs::create_dir(&folder).unwrap();
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&folder.join("project.json")).unwrap();
    rename(&mut session, "Pending while storage absent");
    // If capture tries canonicalization, lock opening, or metadata validation,
    // it fails here. The owned name/reservation can be captured without storage.
    std::fs::rename(&folder, dir.file("temporarily-disconnected")).unwrap();
    let mut driver = Autosave::new();
    let job = driver.check(&session, Duration::from_secs(1)).unwrap();
    assert_eq!(driver.status(&session), SaveStatus::Saving);
    let result = job.write();
    assert!(result.is_err());
    driver.complete(&mut session, job, result);
    assert!(session.dirty);
    assert!(matches!(driver.status(&session), SaveStatus::Failed(_)));
}

#[test]
fn failed_atomic_rename_keeps_destination_and_removes_complete_temporary_file() {
    let dir = Scratch::new();
    let target = dir.file("destination");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), b"existing destination").unwrap();
    let error = persistence::atomic_write(&target, b"complete replacement", false).unwrap_err();
    assert!(
        error.contains("Replace save"),
        "must reach the actual rename boundary: {error}"
    );
    assert_eq!(
        std::fs::read(target.join("keep")).unwrap(),
        b"existing destination"
    );
    assert!(
        !std::fs::read_dir(&dir.0).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|s| s == "tmp"))
    );
}

#[test]
fn untitled_native_edits_remain_recoverable_across_existing_interval() {
    let dir = Scratch::new();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "isolated_untitled_worker", "--ignored"])
        .env("XDG_STATE_HOME", &dir.0)
        .env("SAWDRAFT_UNTITLED_TEST", "1")
        .status()
        .unwrap();
    assert!(status.success());
    let path = dir.file("cabinet-designer/unsaved.cabinet.json");
    let recovered = persistence::load_project(&persistence::recovery_path(&path)).unwrap();
    assert_eq!(recovered.name, "Untitled latest B");
    assert!(
        !path.exists(),
        "temporary protection must not create a primary destination"
    );
}

#[test]
#[ignore = "subprocess with isolated application state"]
fn isolated_untitled_worker() {
    assert!(std::env::var_os("SAWDRAFT_UNTITLED_TEST").is_some());
    #[cfg(feature = "gui")]
    {
        use eframe::egui;
        use std::sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        };
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        let mut app = sawdraft::ui::DesignerApp::new(defaults::empty_project(), None);
        app.set_autosave_clock(Box::new(move || {
            Duration::from_secs(now.load(Ordering::SeqCst))
        }));
        let ctx = egui::Context::default();
        let frame = |app: &mut sawdraft::ui::DesignerApp| {
            let _ = ctx.run(egui::RawInput::default(), |ctx| app.show(ctx));
        };
        rename(&mut app.session, "Untitled A");
        clock.store(29, Ordering::SeqCst);
        frame(&mut app);
        let file = persistence::recovery_path(&persistence::unsaved_project_path());
        assert!(!file.exists());
        for (time, name) in [(30, "Untitled A"), (60, "Untitled latest B")] {
            clock.store(time, Ordering::SeqCst);
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            loop {
                frame(&mut app);
                if persistence::load_project(&file).is_ok_and(|p| p.name == name) {
                    break;
                }
                assert!(std::time::Instant::now() < deadline);
                std::thread::yield_now();
            }
            // Consume completion, then accept another state without changing path.
            for _ in 0..5 {
                frame(&mut app);
            }
            assert!(app.session.dirty);
            assert!(app.session.path.is_none());
            if time == 30 {
                rename(&mut app.session, "Untitled latest B");
            }
        }
    }
    #[cfg(not(feature = "gui"))]
    {
        let mut session = Session::new(defaults::empty_project());
        let mut driver = Autosave::new();
        rename(&mut session, "Untitled latest B");
        assert!(driver.check(&session, Duration::from_secs(29)).is_none());
        let job = driver.check(&session, Duration::from_secs(30)).unwrap();
        let result = job.write();
        driver.complete(&mut session, job, result);
        assert!(session.dirty);
    }
}
