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
fn successful_primary_autosave_preserves_observed_legacy_checkpoint() {
    let dir = Scratch::new();
    let path = dir.file("primary.json");
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&path).unwrap();
    rename(&mut session, "Old checkpoint");
    let checkpoint = session.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    rename(&mut session, "Later accepted primary");
    let mut driver = Autosave::new();
    flush(&mut driver, &mut session, 1);
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
    rename(&mut session, "Even later primary");
    flush(&mut driver, &mut session, 2);
    let expected = session.project().clone();
    drop(session);
    let mut reopened = Session::new(defaults::empty_project());
    reopened.open(&path).unwrap();
    assert_eq!(*reopened.project(), expected);
    // Discovery is a legacy explicit API; #30 does not remove its offer.
    assert_eq!(
        reopened.discover_recovery().unwrap().unwrap().name,
        "Old checkpoint"
    );
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
}

#[test]
fn external_checkpoint_replacement_is_kept_after_successful_primary_write() {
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
    // Routine saving no longer attempts recovery cleanup (#30).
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
fn untitled_edits_remain_unsaved_across_existing_interval() {
    let dir = Scratch::new();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "isolated_untitled_worker", "--ignored"])
        .env("XDG_STATE_HOME", &dir.0)
        .env("SAWDRAFT_UNTITLED_TEST", "1")
        .status()
        .unwrap();
    assert!(status.success());
    let path = dir.file("cabinet-designer/unsaved.cabinet.json");
    assert!(!persistence::recovery_path(&path).exists());
    assert!(
        !path.exists(),
        "untitled work must not create a primary destination"
    );
}

#[test]
#[ignore = "subprocess with isolated application state"]
fn isolated_untitled_worker() {
    assert!(std::env::var_os("SAWDRAFT_UNTITLED_TEST").is_some());
    // The former 30-second recovery contract is superseded by #30. Drive the
    // GUI-used application operation synchronously so absence is deterministic.
    let mut session = Session::new(defaults::empty_project());
    let mut driver = Autosave::new();
    for time in [1, 29, 30, 31, 60, 61] {
        rename(&mut session, &format!("Untitled edit at {time}"));
        assert!(
            driver.check(&session, Duration::from_secs(time)).is_none(),
            "untitled timer must not schedule a recovery write"
        );
        assert!(session.dirty && session.path.is_none());
        assert_eq!(driver.status(&session), SaveStatus::Pending);
    }
    assert!(session.save().is_err());
    #[cfg(feature = "gui")]
    {
        use eframe::egui;
        use std::sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        };
        for size in [[1000.0, 700.0], [1600.0, 1000.0]] {
            let dir = Scratch::new();
            let incoming = dir.file("incoming.json");
            persistence::save_project(&defaults::empty_project(), &incoming).unwrap();
            let mut app = sawdraft::ui::DesignerApp::new(defaults::demo_project(), None);
            let clock = Arc::new(AtomicU64::new(0));
            let now = clock.clone();
            app.set_autosave_clock(Box::new(move || {
                Duration::from_secs(now.load(Ordering::SeqCst))
            }));
            let ctx = egui::Context::default();
            let frame = |app: &mut sawdraft::ui::DesignerApp| {
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(size[0], size[1]),
                        )),
                        ..Default::default()
                    },
                    |ctx| app.show(ctx),
                );
            };
            rename(&mut app.session, "Edited demo must be named");
            let expected = app.session.project().clone();
            for time in [1, 31, 62] {
                clock.store(time, Ordering::SeqCst);
                frame(&mut app);
                assert!(app.session.dirty && app.session.path.is_none());
                assert_eq!(*app.session.project(), expected);
            }
            app.queue_open_project(incoming);
            for _ in 0..3 {
                frame(&mut app);
            }
            assert_eq!(
                app.transition_outcome(),
                sawdraft::application::transitions::TransitionOutcome::NeedsName
            );
            assert!(!app.widget_rects.contains_key("unsaved.cancel"));
            assert!(app.session.dirty && app.session.path.is_none());
            assert_eq!(*app.session.project(), expected);
            app.queue_save_as_choice(None);
            frame(&mut app);
            assert!(app.session.dirty && app.session.path.is_none());
            assert_eq!(*app.session.project(), expected);
        }
    }
}
