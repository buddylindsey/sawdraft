#![cfg(feature = "gui")]
//! Existing Save As entry-point wiring; no new API is needed by these tests.
//! New resolution controls use the normal widget receipts:
//! transition.fix_input, transition.keep_previous, transition.cancel.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{Event, Key, Modifiers};
use sawdraft::{measure::Length, persistence};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::*;

#[test]
fn save_as_resolves_invalid_input_by_fix_keep_previous_or_cancel() {
    for size in sizes() {
        for resolution in ["fix", "previous", "cancel"] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("copy.json");
            let later = dir.file("fresh-request.json");
            let mut app = fixture();
            app.session.save_as(&source).unwrap();
            let original = app.session.project().clone();
            let source_bytes = std::fs::read(&source).unwrap();
            let identity = app.session.instance_id();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", "1/");
            let field_focus = ui.ctx.memory(|m| m.focused()).expect("width has focus");
            let text = ui.save_as(&mut app, Some(&copy));
            assert!(!copy.exists());
            assert_eq!(app.session.project(), &original);
            assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
            assert_owned(&source);
            assert!(
                text.contains("1/"),
                "rejected input must remain explained: {text}"
            );
            assert!(
                text.contains("Fix it") && text.contains("Keep previous value"),
                "blocked Save As must offer Fix it and Keep previous value: {text}"
            );
            for control in [
                "transition.fix_input",
                "transition.keep_previous",
                "transition.cancel",
            ] {
                let rect = app
                    .widget_rects
                    .get(control)
                    .expect("resolution control receipt");
                assert!(
                    eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, size)
                        .contains_rect(*rect)
                );
            }
            match resolution {
                "fix" => {
                    ui.click(&mut app, "transition.fix_input");
                    assert_eq!(
                        ui.ctx.memory(|m| m.focused()),
                        Some(field_focus),
                        "Fix it must focus the rejected field"
                    );
                    assert!(
                        !copy.exists(),
                        "Fix it is not permission to copy the old value"
                    );
                    assert_eq!(width(&app), Length::whole(36));
                    // Type into the focus restored by Fix it; do not click the field.
                    ui.frame(
                        &mut app,
                        vec![
                            Event::Key {
                                key: Key::A,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers {
                                    ctrl: true,
                                    command: true,
                                    ..Modifiers::NONE
                                },
                            },
                            Event::Text("42".into()),
                        ],
                    );
                    ui.save_as(&mut app, Some(&copy));
                }
                "previous" => {
                    ui.click(&mut app, "transition.keep_previous");
                    // Progress may resume immediately or on the repeated explicit command.
                    if !copy.exists() {
                        ui.save_as(&mut app, Some(&copy));
                    }
                    assert!(
                        !app.session.can_undo(),
                        "resolving rejected text is not a design edit"
                    );
                }
                "cancel" => {
                    ui.click(&mut app, "transition.cancel");
                    ui.settle(&mut app);
                    assert!(!copy.exists());
                    assert_eq!(app.session.instance_id(), identity);
                    assert_eq!(app.session.path.as_ref(), Some(&source));
                    assert_eq!(app.cabinet_id.as_deref(), Some("base"));
                    assert_eq!(app.session.project(), &original);
                    assert_owned(&source);
                    ui.type_active(&mut app, "cabinet.width", "42");
                    ui.save_as(&mut app, Some(&later));
                }
                _ => unreachable!(),
            }
            let target = if resolution == "cancel" {
                &later
            } else {
                &copy
            };
            until(&ui, &mut app, "resolved Save As must publish", |a, _| {
                a.session.path.as_ref() == Some(target)
            });
            assert_eq!(
                persistence::load_project(target)
                    .unwrap()
                    .cabinet("base")
                    .unwrap()
                    .2
                    .width,
                Length::whole(if resolution == "previous" { 36 } else { 42 })
            );
            assert_owned(target);
            assert!(!ui.settle(&mut app).contains("Not applied: 1/"));
            if resolution == "cancel" {
                assert!(!copy.exists(), "cancelled intent must never resume");
            }
        }
    }
}

#[test]
fn same_physical_target_save_as_waits_for_reserved_write_and_publishes_42() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let alias = dir.0.join(".").join("source.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        let bytes = std::fs::read(&source).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let gate = StorageGate::install(&mut app);
        let ui = Ui::new(size);
        files::rename(&mut app.session, "Held 36-inch write");
        clock.store(1000, Ordering::SeqCst);
        let old = gate.started(&ui, &mut app);
        assert_eq!(old.cabinet("base").unwrap().2.width, Length::whole(36));
        set_width(&mut app, 42);
        let latest = app.session.project().clone();
        for _ in 0..3 {
            let text = ui.save_as(&mut app, Some(&alias));
            assert!(
                !text.contains("Could not save") && !text.contains("Couldn't save"),
                "same-target Save As must wait for reservation instead of failing: {text}"
            );
            assert_eq!(gate.count(), 1);
            assert_eq!(std::fs::read(&source).unwrap(), bytes);
            assert_eq!(app.session.project(), &latest);
            assert_owned(&source);
        }
        gate.finish(Ok(()));
        // Any newer autosave is permitted to finish; no periodic clock advance.
        gate.finish(Ok(()));
        until(
            &ui,
            &mut app,
            "same-target Save As must resume after reservation and publish 42",
            |a, _| !a.session.dirty,
        );
        assert_eq!(persistence::load_project(&source).unwrap(), latest);
        assert_eq!(app.session.path.as_ref(), Some(&source));
        assert_owned(&source);
        assert!(app.session.undo());
        assert_eq!(width(&app), Length::whole(36));
    }
}
