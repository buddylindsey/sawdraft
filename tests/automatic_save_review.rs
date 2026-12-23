//! Deterministic regressions for the independent review findings.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{
    application::{Session, autosave::Autosave},
    defaults, persistence,
};
use std::time::Duration;
use support::{Scratch, rename};

fn copy_over_current(alias: bool) {
    let dir = Scratch::new();
    let primary = dir.file("primary.json");
    let source = dir.file("source.json");
    let mut session = Session::new(defaults::empty_project());
    session.save_as(&primary).unwrap();
    let original = std::fs::read(&primary).unwrap();
    let mut other = defaults::empty_project();
    other.name = "Separate snapshot".into();
    persistence::save_project(&other, &source).unwrap();
    let source_bytes = std::fs::read(&source).unwrap();
    let destination = if alias {
        let link = dir.file("linked-directory");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&dir.0, &link).unwrap();
        link.join("primary.json")
    } else {
        primary.clone()
    };
    rename(&mut session, "Outgoing accepted edits");
    let expected = session.project().clone();
    let identity = session.instance_id();
    let mut driver = Autosave::new();
    let job = driver.check(&session, Duration::from_secs(1)).unwrap();
    let error = session
        .open_copy(&source, &destination, true)
        .expect_err("copy must reserve an in-flight destination");
    assert!(error.contains("still saving"), "{error}");
    assert_eq!(session.instance_id(), identity);
    assert_eq!(*session.project(), expected);
    assert!(session.dirty && session.can_undo());
    assert_eq!(std::fs::read(&primary).unwrap(), original);
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    let result = job.write();
    driver.complete(&mut session, job, result);
    session.open_copy(&source, &destination, true).unwrap();
    assert_eq!(*session.project(), other);
    assert_eq!(persistence::load_project(&primary).unwrap(), other);
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
}
#[test]
fn copy_over_current_waits_for_autosave() {
    copy_over_current(false);
}
#[test]
#[cfg(unix)]
fn copy_over_physical_alias_waits_for_autosave() {
    copy_over_current(true);
}

#[test]
fn untitled_transitions_preserve_explicit_legacy_recovery() {
    let dir = Scratch::new();
    let mut failures = Vec::new();
    for scenario in [
        "discard-late",
        "discard-published",
        "save-as-late",
        "save-as-published",
    ] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "isolated_recovery_lifecycle",
                "--ignored",
                "--nocapture",
            ])
            .env("XDG_STATE_HOME", dir.file(scenario))
            .env("SAWDRAFT_REVIEW_WORKER", scenario)
            .output()
            .unwrap();
        if !output.status.success() {
            failures.push(format!(
                "{scenario}: {}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
#[ignore = "isolated recovery slot subprocess"]
fn isolated_recovery_lifecycle() {
    assert!(std::env::var_os("SAWDRAFT_REVIEW_WORKER").is_some());
    let scenario = std::env::var("SAWDRAFT_REVIEW_WORKER").unwrap();
    let dir = Scratch::new();
    let base = persistence::unsaved_project_path();
    let file = persistence::recovery_path(&base);
    // #30 retires the old delayed-write handshake from routine operation.
    // Keep explicit legacy-helper coverage on either side of each transition.
    for save_as in [false, true] {
        for published in [false, true] {
            if save_as != scenario.starts_with("save-as")
                || published != scenario.ends_with("published")
            {
                continue;
            }
            let mut session = Session::new(defaults::empty_project());
            rename(&mut session, "Outgoing untitled A");
            let mut driver = Autosave::new();
            let bytes = if published {
                let file = session.save_recovery().unwrap().unwrap();
                Some(std::fs::read(file).unwrap())
            } else {
                None
            };
            assert!(
                driver.check(&session, Duration::from_secs(30)).is_none(),
                "untitled timer must not schedule a recovery write"
            );
            if save_as {
                session.save_as(&dir.file("saved.json")).unwrap();
            } else {
                session.discard_changes().unwrap();
                session = Session::new(defaults::empty_project());
            }
            assert_eq!(
                std::fs::read(&file).ok(),
                bytes,
                "routine transition must preserve the legacy slot"
            );
            if save_as {
                assert_eq!(
                    persistence::load_project(session.path.as_ref().unwrap()).unwrap(),
                    *session.project()
                );
                session = Session::new(defaults::empty_project());
            }
            rename(&mut session, "Subsequent untitled B");
            assert!(driver.check(&session, Duration::from_secs(60)).is_none());
            assert!(session.dirty && session.path.is_none());
            assert_eq!(std::fs::read(&file).ok(), bytes);
            session.discard_changes().unwrap();
            assert_eq!(std::fs::read(&file).ok(), bytes);
            if file.exists() {
                std::fs::remove_file(&file).unwrap();
            }
        }
    }
    // Routine Save As must preserve externally replaced legacy bytes and ownership.
    for owned in [false, true] {
        let mut session = Session::new(defaults::empty_project());
        rename(&mut session, "Captured checkpoint");
        let mut driver = Autosave::new();
        session.save_recovery().unwrap();
        assert!(driver.check(&session, Duration::from_secs(30)).is_none());
        let mut external = session.project().clone();
        external.name = "Newer or unrelated replacement".into();
        persistence::save_project(&external, &file).unwrap();
        let bytes = std::fs::read(&file).unwrap();
        let mut owner = Session::new(defaults::empty_project());
        if owned {
            owner.open(&file).unwrap();
        }
        session.save_as(&dir.file("rescued.json")).unwrap();
        assert!(!session.dirty);
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        drop(owner);
        std::fs::remove_file(&file).unwrap();
    }
}

#[test]
#[cfg(feature = "gui")]
fn restored_recovery_autosaves_on_idle_and_explains_safe_alternative() {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    };
    for size in [[1600.0, 1000.0], [1000.0, 700.0]] {
        let dir = Scratch::new();
        let path = dir.file("primary.json");
        let saved = defaults::empty_project();
        persistence::save_project(&saved, &path).unwrap();
        let mut recovered = saved.clone();
        recovered.name = "Recovered alternative".into();
        persistence::save_recovery(&recovered, &path).unwrap();
        let recovery_bytes = std::fs::read(persistence::recovery_path(&path)).unwrap();
        let mut app = sawdraft::ui::DesignerApp::new(saved.clone(), Some(path.clone()));
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_secs(now.load(Ordering::SeqCst))
        }));
        let ctx = egui::Context::default();
        let frame = |app: &mut sawdraft::ui::DesignerApp, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(size[0], size[1]),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            )
        };
        for _ in 0..3 {
            let _ = frame(&mut app, vec![]);
        }
        let output = frame(&mut app, vec![]);
        fn text(shape: &egui::Shape, out: &mut String) {
            match shape {
                egui::Shape::Text(t) => out.push_str(t.galley.text()),
                egui::Shape::Vec(v) => {
                    for s in v {
                        text(s, out);
                    }
                }
                _ => {}
            }
        }
        let mut visible = String::new();
        for shape in output.shapes {
            text(&shape.shape, &mut visible);
        }
        assert!(visible.contains("automatically updates"), "{visible}");
        assert!(visible.contains("before opening"), "{visible}");
        let pos = app.widget_rects["recovery.restore"].center();
        for pressed in [true, false] {
            let _ = frame(
                &mut app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        assert_eq!(*app.session.project(), recovered);
        let output = frame(&mut app, vec![]);
        let mut status = String::new();
        for shape in output.shapes {
            text(&shape.shape, &mut status);
        }
        assert!(status.contains("automatically"), "{status}");
        assert_eq!(persistence::load_project(&path).unwrap(), saved);
        clock.store(1, Ordering::SeqCst);
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while app.session.dirty {
            let _ = frame(&mut app, vec![]);
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(persistence::load_project(&path).unwrap(), recovered);
        assert_eq!(
            std::fs::read(persistence::recovery_path(&path)).unwrap(),
            recovery_bytes
        );
    }
    let guide = include_str!("../docs/USER_GUIDE.md");
    assert!(guide.contains("before opening the automatic copy"));
    assert!(!guide.contains("Your saved file is unchanged until Save"));
}
