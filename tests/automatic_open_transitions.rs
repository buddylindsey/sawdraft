#![cfg(feature = "gui")]
//! Issue #33: actual Open/Recent input, backed by the normal Session/transition
//! operations. Frozen scheduler time and explicit storage releases avoid sleeps.
//! Native visual inspection at both sizes remains implementation acceptance work.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{
    application::{Session, transitions::TransitionOutcome},
    measure::Length,
    model::Project,
    persistence,
    ui::{DesignerApp, RecentProjects},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};
use support::*;

fn snapshot(app: &DesignerApp, path: &Path, inches: i64) -> Project {
    let mut project = app.session.project().clone();
    project.name = format!("Incoming {inches}");
    project.rooms[0].runs[0].cabinets[0].width = Length::whole(inches);
    persistence::save_project(&project, path).unwrap();
    project
}

fn history(path: &Path) -> Vec<PathBuf> {
    RecentProjects::load(path.to_path_buf())
        .unwrap()
        .entries()
        .iter()
        .map(|e| e.path.clone())
        .collect()
}

fn seed_history(app: &mut DesignerApp, history: &Path, target: &Path) {
    RecentProjects::load(history.to_path_buf())
        .unwrap()
        .record_activation(target, "Incoming")
        .unwrap();
    app.enable_recent_projects(history.to_path_buf());
}

fn choose(ui: &Ui, app: &mut DesignerApp, choice: Option<PathBuf>) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    app.set_open_picker(Box::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        choice.clone()
    }));
    ui.click(app, "file.menu");
    ui.click(app, "open");
    calls
}

fn open(ui: &Ui, app: &mut DesignerApp, path: &Path, recent: bool) -> Arc<AtomicUsize> {
    if recent {
        app.set_open_picker(Box::new(|| panic!("recent row must not invoke chooser")));
        ui.click(app, "file.menu");
        // Each scenario seeds one target behind the active source.
        ui.click(app, "file.recent.1");
        Arc::new(AtomicUsize::new(0))
    } else {
        choose(ui, app, Some(path.to_path_buf()))
    }
}

fn no_save_question(app: &DesignerApp) {
    assert!(
        !app.widget_rects.contains_key("unsaved.cancel"),
        "Open must automatically settle outgoing work instead of asking Save/Discard/Keep editing"
    );
}

fn activated(ui: &Ui, app: &mut DesignerApp, target: &Path, expected: &Project) {
    until(ui, app, "Open must activate the intended target", |a, _| {
        a.session.path.as_deref() == Some(target)
    });
    assert_eq!(app.session.project(), expected);
    assert!(!app.session.dirty);
    assert!(
        !app.session.can_undo() && !app.session.can_redo(),
        "Open starts fresh Undo history"
    );
    assert!(
        !app.session.undo(),
        "outgoing Undo cannot reach incoming content"
    );
    assert_owned(target);
    no_save_question(app);
}

#[test]
fn chooser_and_recent_flush_focused_42_before_tick_and_activate_once() {
    for size in sizes() {
        for recent in [false, true] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let target = dir.file("target.json");
            let recents = dir.file("history.json");
            let mut app = fixture();
            app.session.save_as(&source).unwrap();
            let initial = app.session.project().clone();
            let expected = snapshot(&app, &target, 30);
            let target_bytes = std::fs::read(&target).unwrap();
            seed_history(&mut app, &recents, &target);
            let before_history = std::fs::read(&recents).unwrap();
            let identity = app.session.instance_id();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", "42");
            let gate = StorageGate::install(&mut app);
            let picker = open(&ui, &mut app, &target, recent);
            no_save_question(&app);
            let captured = gate.started(&ui, &mut app);
            assert_eq!(captured.cabinet("base").unwrap().2.width, Length::whole(42));
            assert_eq!(width(&app), Length::whole(42));
            assert_eq!(app.session.instance_id(), identity);
            assert_eq!(persistence::load_project(&source).unwrap(), initial);
            assert_eq!(std::fs::read(&recents).unwrap(), before_history);
            assert_owned(&source);
            // A repeated delivered choice cannot replace or duplicate the intent.
            for _ in 0..3 {
                app.queue_open_project(target.clone());
                ui.frame(&mut app, vec![]);
                assert_eq!(app.session.instance_id(), identity);
                assert_eq!(gate.count(), 1);
            }
            gate.finish(Ok(()));
            activated(&ui, &mut app, &target, &expected);
            assert_eq!(picker.load(Ordering::SeqCst), usize::from(!recent));
            let incoming_id = app.session.instance_id();
            assert_ne!(incoming_id, identity);
            assert_eq!(persistence::load_project(&source).unwrap(), captured);
            assert_eq!(history(&recents), vec![target.clone(), source.clone()]);
            let recorded = std::fs::read(&recents).unwrap();
            for _ in 0..12 {
                ui.frame(&mut app, vec![]);
            }
            assert_eq!(app.session.instance_id(), incoming_id, "activate only once");
            assert_eq!(std::fs::read(&recents).unwrap(), recorded);
            assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
            assert_eq!(gate.count(), 1);
            assert!(Session::open_owned(&source).is_ok());
        }
    }
}

#[test]
fn failed_or_cancelled_target_keeps_accepted_work_undo_ownership_and_history() {
    for size in sizes() {
        for recent in [false, true] {
            for failure in ["missing", "malformed", "invalid", "owned", "cancel"] {
                if recent && failure == "cancel" {
                    continue;
                }
                let dir = files::Scratch::new();
                let source = dir.file("source.json");
                let target = dir.file("target.json");
                let recents = dir.file("history.json");
                let mut app = fixture();
                app.session.save_as(&source).unwrap();
                let good = snapshot(&app, &target, 30);
                let owner = if failure == "owned" {
                    Some(Session::open_owned(&target).unwrap())
                } else {
                    None
                };
                match failure {
                    "missing" => std::fs::remove_file(&target).unwrap(),
                    "malformed" => std::fs::write(&target, "{broken JSON").unwrap(),
                    "invalid" => std::fs::write(&target, "{}").unwrap(),
                    _ => (),
                }
                let target_bytes = std::fs::read(&target).ok();
                seed_history(&mut app, &recents, &target);
                let history_bytes = std::fs::read(&recents).unwrap();
                let identity = app.session.instance_id();
                let ui = Ui::new(size);
                // Cancellation must preserve already accepted work, regardless of
                // whether the adapter asks for the choice before or after flush.
                set_width(&mut app, 42);
                let accepted = app.session.project().clone();
                if failure == "cancel" {
                    let calls = choose(&ui, &mut app, None);
                    until(&ui, &mut app, "cancelled chooser must finish", |a, _| {
                        calls.load(Ordering::SeqCst) == 1 && a.pending_transition().is_none()
                    });
                } else {
                    open(&ui, &mut app, &target, recent);
                    no_save_question(&app);
                    until(
                        &ui,
                        &mut app,
                        "target failure must be reported",
                        |a, text| {
                            a.report_status().contains("Could not open")
                                || text.contains("already open")
                                || a.widget_rects.contains_key("recent.missing.dismiss")
                        },
                    );
                }
                no_save_question(&app);
                assert_eq!(app.session.instance_id(), identity);
                assert_eq!(app.session.path.as_ref(), Some(&source));
                assert_eq!(app.session.project(), &accepted);
                assert_owned(&source);
                assert_eq!(std::fs::read(&target).ok(), target_bytes);
                assert_eq!(std::fs::read(&recents).unwrap(), history_bytes);
                assert!(app.session.undo());
                assert_eq!(width(&app), Length::whole(36));
                assert!(app.session.redo());
                assert_eq!(app.session.project(), &accepted);
                if failure == "owned" {
                    assert!(app.widget_rects.contains_key("ownership.copy"));
                    ui.click(&mut app, "ownership.cancel");
                    assert_owned(&target);
                }
                if recent && failure == "missing" {
                    assert!(app.widget_rects.contains_key("recent.missing.remove"));
                    ui.click(&mut app, "recent.missing.dismiss");
                    assert_eq!(std::fs::read(&recents).unwrap(), history_bytes);
                }
                drop(owner);
                persistence::save_project(&good, &target).unwrap();
                open(&ui, &mut app, &target, recent);
                activated(&ui, &mut app, &target, &good);
                assert_eq!(persistence::load_project(&source).unwrap(), accepted);
                assert_eq!(history(&recents), vec![target, source]);
            }
        }
    }
}

#[test]
fn original_save_failure_blocks_open_until_retry_or_rescue() {
    for size in sizes() {
        for recent in [false, true] {
            for rescue in [false, true] {
                let dir = files::Scratch::new();
                let source = dir.file("source.json");
                let target = dir.file("target.json");
                let copy = dir.file("rescued.json");
                let recents = dir.file("history.json");
                let mut app = fixture();
                app.session.save_as(&source).unwrap();
                let original = std::fs::read(&source).unwrap();
                let incoming = snapshot(&app, &target, 30);
                let target_bytes = std::fs::read(&target).unwrap();
                seed_history(&mut app, &recents, &target);
                let history_bytes = std::fs::read(&recents).unwrap();
                let identity = app.session.instance_id();
                let ui = Ui::new(size);
                select_width(&ui, &mut app);
                ui.type_active(&mut app, "cabinet.width", "42");
                let gate = StorageGate::install(&mut app);
                open(&ui, &mut app, &target, recent);
                no_save_question(&app);
                let accepted = gate.started(&ui, &mut app);
                gate.finish(Err("injected original destination unavailable".into()));
                until(
                    &ui,
                    &mut app,
                    "save failure must offer retry and rescue",
                    |a, text| {
                        text.contains("Couldn't save")
                            && a.widget_rects.contains_key("autosave.retry")
                            && a.widget_rects.contains_key("autosave.save_copy")
                    },
                );
                for _ in 0..8 {
                    ui.frame(&mut app, vec![]);
                }
                assert_eq!(gate.count(), 1, "failure cannot spin implicit retries");
                assert_eq!(app.session.instance_id(), identity);
                assert_eq!(app.session.project(), &accepted);
                assert!(app.session.can_undo());
                assert_owned(&source);
                assert_eq!(std::fs::read(&source).unwrap(), original);
                assert_eq!(std::fs::read(&recents).unwrap(), history_bytes);
                if rescue {
                    let destination = copy.clone();
                    app.set_save_picker(Box::new(move || Some(destination.clone())));
                    ui.click(&mut app, "autosave.save_copy");
                    until(&ui, &mut app, "rescue must stay in the new copy", |a, _| {
                        a.session.path.as_ref() == Some(&copy)
                    });
                    for _ in 0..12 {
                        ui.frame(&mut app, vec![]);
                    }
                    assert_eq!(app.session.instance_id(), identity);
                    assert_eq!(app.session.path.as_ref(), Some(&copy));
                    assert_eq!(app.session.project(), &accepted);
                    assert_eq!(persistence::load_project(&copy).unwrap(), accepted);
                    assert_eq!(std::fs::read(&source).unwrap(), original);
                    assert_eq!(gate.count(), 1);
                    assert!(app.pending_transition().is_none());
                    assert_owned(&copy);
                    assert!(app.session.undo());
                    assert_eq!(width(&app), Length::whole(36));
                    assert_eq!(history(&recents), vec![copy, source, target.clone()]);
                } else {
                    ui.click(&mut app, "autosave.retry");
                    assert_eq!(gate.started(&ui, &mut app), accepted);
                    assert_eq!(app.session.instance_id(), identity);
                    gate.finish(Ok(()));
                    activated(&ui, &mut app, &target, &incoming);
                    assert_eq!(persistence::load_project(&source).unwrap(), accepted);
                    assert_eq!(gate.count(), 2);
                }
                assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
            }
        }
    }
}

#[test]
fn repeated_equal_identity_opens_wait_for_latest_save_and_reject_stale_frames() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let target = dir.file("target.json");
        let recents = dir.file("history.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        let expected = snapshot(&app, &target, 30);
        let target_bytes = std::fs::read(&target).unwrap();
        seed_history(&mut app, &recents, &target);
        let clock = Arc::new(AtomicU64::new(0));
        let time = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(time.load(Ordering::SeqCst))
        }));
        let ui = Ui::new(size);
        let gate = StorageGate::install(&mut app);
        files::rename(&mut app.session, "Held 36-inch snapshot");
        clock.store(1000, Ordering::SeqCst);
        let held = gate.started(&ui, &mut app);
        assert_eq!(held.cabinet("base").unwrap().2.width, Length::whole(36));
        select_width(&ui, &mut app);
        ui.type_active(&mut app, "cabinet.width", "42");
        open(&ui, &mut app, &target, false);
        no_save_question(&app);
        let outgoing_id = app.session.instance_id();
        let accepted = app.session.project().clone();
        assert_eq!(accepted.cabinet("base").unwrap().2.width, Length::whole(42));
        assert_eq!(
            (held.id.clone(), held.revision),
            (expected.id.clone(), expected.revision)
        );
        gate.finish(Ok(()));
        assert_eq!(gate.started(&ui, &mut app), accepted);
        assert_eq!(persistence::load_project(&source).unwrap(), held);
        assert_eq!(
            app.session.instance_id(),
            outgoing_id,
            "36-inch completion cannot release 42-inch Open"
        );
        assert_owned(&source);
        // Queue real asynchronous report work from the outgoing snapshot. Any
        // delivered feedback after replacement must belong to the incoming Session.
        let (report_key, _) = app.request_export_to(&dir.file("outgoing-report")).unwrap();
        assert_eq!(report_key.session_id, outgoing_id);
        gate.finish(Ok(()));
        activated(&ui, &mut app, &target, &expected);
        assert_eq!(persistence::load_project(&source).unwrap(), accepted);
        for (next, project) in [
            (&source, &accepted),
            (&target, &expected),
            (&source, &accepted),
            (&target, &expected),
        ] {
            let previous_id = app.session.instance_id();
            // Keep an inspector draft alive until the command's frame.
            select_width(&ui, &mut app);
            let value = width(&app).to_string();
            ui.type_active(&mut app, "cabinet.width", &value);
            open(&ui, &mut app, next, true);
            activated(&ui, &mut app, next, project);
            assert_ne!(app.session.instance_id(), previous_id);
            clock.fetch_add(2000, Ordering::SeqCst);
            ui.settle(&mut app);
            for _ in 0..8 {
                ui.frame(&mut app, vec![]);
            }
            assert_eq!(app.session.project(), project);
            assert_eq!(app.session.path.as_ref(), Some(next));
            if let Some((key, _, _)) = app.report_export_feedback() {
                assert_eq!(
                    key.session_id,
                    app.session.instance_id(),
                    "outgoing report feedback leaked"
                );
            }
            assert_eq!(persistence::load_project(&source).unwrap(), accepted);
            assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
        }
        assert_eq!(
            gate.count(),
            2,
            "incoming clean snapshots must not inherit an outgoing draft/write"
        );
    }
}

#[test]
fn open_invalid_input_requires_explicit_resolution_before_replacement() {
    for size in sizes() {
        for recent in [false, true] {
            for keep in [false, true] {
                let dir = files::Scratch::new();
                let source = dir.file("source.json");
                let target = dir.file("target.json");
                let mut app = fixture();
                app.session.save_as(&source).unwrap();
                let expected = snapshot(&app, &target, 30);
                seed_history(&mut app, &dir.file("history.json"), &target);
                let identity = app.session.instance_id();
                let ui = Ui::new(size);
                select_width(&ui, &mut app);
                ui.type_active(&mut app, "cabinet.width", "1/");
                let focus = ui.ctx.memory(|m| m.focused()).unwrap();
                open(&ui, &mut app, &target, recent);
                no_save_question(&app);
                assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
                assert_eq!(app.session.instance_id(), identity);
                assert_eq!(width(&app), Length::whole(36));
                assert_eq!(
                    persistence::load_project(&source)
                        .unwrap()
                        .cabinet("base")
                        .unwrap()
                        .2
                        .width,
                    Length::whole(36)
                );
                assert_owned(&source);
                if keep {
                    ui.click(&mut app, "transition.keep_previous");
                } else {
                    ui.click(&mut app, "transition.fix_input");
                    assert_eq!(ui.ctx.memory(|m| m.focused()), Some(focus));
                    ui.type_active(&mut app, "cabinet.width", "42");
                    ui.frame(
                        &mut app,
                        vec![eframe::egui::Event::Key {
                            key: eframe::egui::Key::Enter,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: eframe::egui::Modifiers::NONE,
                        }],
                    );
                }
                activated(&ui, &mut app, &target, &expected);
                assert_eq!(
                    persistence::load_project(&source)
                        .unwrap()
                        .cabinet("base")
                        .unwrap()
                        .2
                        .width,
                    Length::whole(if keep { 36 } else { 42 })
                );
            }
        }
    }
}
