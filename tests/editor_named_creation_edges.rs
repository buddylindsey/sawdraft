#![cfg(feature = "gui")]
#[path = "support/quit.rs"]
mod support;
use eframe::egui::{Event, Key, Modifiers};
use sawdraft::{application::Session, measure::Length, persistence};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::*;

fn new(ui: &mut Ui) {
    ui.click("file.menu");
    ui.click("new");
}
fn form(ui: &mut Ui, folder: &std::path::Path) {
    ui.until("New reaches the shared form", |u, _| {
        u.editor().widget_rects.contains_key("new.create")
    });
    text(ui, "new.name", "Kitchen alternate");
    text(ui, "new.folder", folder.to_str().unwrap());
}
fn text(ui: &mut Ui, key: &str, value: &str) {
    ui.click(key);
    ui.frame(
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
            Event::Text(value.into()),
        ],
        false,
    );
}

#[test]
fn named_new_keeps_old_save_as_worker_and_window_dependencies() {
    if isolated("named_new_keeps_old_save_as_worker_and_window_dependencies") {
        return;
    }
    for direct in [false, true] {
        let dir = Scratch::new();
        let original = dir.file("original.json");
        let copy = dir.file("copy.json");
        let target = dir.file("Kitchen alternate.cabinet.json");
        fixture(&original);
        let mut ui = Ui::new(&original, direct);
        let gate = Gate::install(&mut ui);
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        ui.editor().set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        ui.type_width("42");
        ui.enter();
        clock.store(1000, Ordering::SeqCst);
        let held = gate.started(&mut ui);
        let original_bytes = std::fs::read(&original).unwrap();
        ui.type_width("44");
        let destination = copy.clone();
        ui.editor()
            .set_save_picker(Box::new(move || Some(destination.clone())));
        ui.click("file.menu");
        ui.click("save_as");
        let outgoing = ui.editor().session.project().clone();
        saved_width(&copy, 44);
        new(&mut ui);
        form(&mut ui, &dir.0);
        ui.click("new.create");
        assert_eq!(ui.editor().session.path.as_ref(), Some(&target));
        assert!(!ui.editor().session.can_undo());
        let fresh = ui.editor().session.project().clone();
        assert_eq!(persistence::load_project(&target).unwrap(), fresh);
        owned(&original);
        owned(&target);
        assert!(Session::open_owned(&copy).is_ok());
        assert_eq!(std::fs::read(&original).unwrap(), original_bytes);
        gate.finish(Ok(()));
        ui.until(
            "old completion consumed and reservation released",
            |_, _| Session::open_owned(&original).is_ok(),
        );
        assert_eq!(persistence::load_project(&original).unwrap(), held);
        assert_eq!(persistence::load_project(&copy).unwrap(), outgoing);
        assert_eq!(ui.editor().session.project(), &fresh);
        assert!(!ui.editor().session.dirty);
        // The same clock/writer/mailbox must still serve the incoming document.
        let mut edited = fresh;
        edited.name = "Incoming edit".into();
        let proposal = ui.editor().session.preview_project(edited.clone());
        ui.editor().session.apply(proposal).unwrap();
        let edited = ui.editor().session.project().clone();
        clock.store(2000, Ordering::SeqCst);
        assert_eq!(gate.started(&mut ui), edited);
        gate.finish(Ok(()));
        ui.until("new worker completion consumed", |u, _| {
            !u.editor().session.dirty
        });
        assert_eq!(persistence::load_project(&target).unwrap(), edited);
        assert_eq!(gate.count(), 2);
        // The original Save As picker survives the handoff too.
        ui.click("file.menu");
        ui.click("save_as");
        assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
        assert_eq!(persistence::load_project(&copy).unwrap(), edited);
        ui.stays();
    }
}

#[test]
fn standalone_untitled_new_names_outgoing_separately_and_cancel_preserves_it() {
    if isolated("standalone_untitled_new_names_outgoing_separately_and_cancel_preserves_it") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    fixture(&source);
    let mut ui = Ui::new(&source, true);
    ui.editor().session = Session::new(persistence::load_project(&source).unwrap());
    ui.type_width("42");
    ui.enter();
    let outgoing = ui.editor().session.project().clone();
    let identity = ui.editor().session.instance_id();
    ui.editor().set_save_picker(Box::new(|| None));
    new(&mut ui);
    assert_eq!(ui.editor().session.instance_id(), identity);
    assert!(ui.editor().session.path.is_none());
    assert!(ui.editor().session.can_undo());
    assert!(ui.editor().pending_transition().is_none());
    assert!(!ui.editor().widget_rects.contains_key("new.create"));
    let rescued = dir.file("Outgoing design.json");
    let destination = rescued.clone();
    ui.editor()
        .set_save_picker(Box::new(move || Some(destination.clone())));
    new(&mut ui);
    form(&mut ui, &dir.0);
    assert_eq!(persistence::load_project(&rescued).unwrap(), outgoing);
    assert_eq!(ui.editor().session.instance_id(), identity);
    owned(&rescued);
    ui.click("new.create");
    let target = dir.file("Kitchen alternate.cabinet.json");
    assert_eq!(ui.editor().session.path.as_ref(), Some(&target));
    assert!(ui.editor().session.project().rooms[0].runs.is_empty());
    assert!(!ui.editor().session.can_undo());
    assert_eq!(persistence::load_project(&rescued).unwrap(), outgoing);
    saved_width(&rescued, 42);
}

#[test]
fn new_rechecks_saved_state_after_form_and_copy_rescue_cancels_intent() {
    if isolated("new_rechecks_saved_state_after_form_and_copy_rescue_cancels_intent") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    fixture(&source);
    let mut ui = Ui::new(&source, false);
    new(&mut ui);
    form(&mut ui, &dir.0);
    let intent = ui.editor().pending_transition().unwrap();
    let gate = Gate::install(&mut ui);
    // An application edit after the form opened invalidates its earlier readiness.
    pending::set_width(ui.editor(), 42);
    let accepted = ui.editor().session.project().clone();
    assert_eq!(gate.started(&mut ui), accepted);
    assert_eq!(ui.editor().pending_transition(), Some(intent));
    assert!(!ui.editor().widget_rects.contains_key("new.create"));
    assert!(!dir.file("Kitchen alternate.cabinet.json").exists());
    gate.finish(Err("injected failure after form".into()));
    ui.until("shared rescue available", |u, _| {
        u.editor().widget_rects.contains_key("autosave.save_copy")
    });
    let rescued = dir.file("Rescued.json");
    let destination = rescued.clone();
    ui.editor()
        .set_save_picker(Box::new(move || Some(destination.clone())));
    ui.click("autosave.save_copy");
    assert_eq!(ui.editor().session.path.as_ref(), Some(&rescued));
    assert!(ui.editor().pending_transition().is_none());
    assert!(!ui.editor().widget_rects.contains_key("new.create"));
    assert_eq!(persistence::load_project(&rescued).unwrap(), accepted);
    assert_eq!(pending::width(ui.editor()), Length::whole(42));
    owned(&rescued);
    assert!(!dir.file("Kitchen alternate.cabinet.json").exists());
    new(&mut ui);
    form(&mut ui, &dir.0);
    ui.click("new.create");
    assert_eq!(
        ui.editor().session.path.as_ref(),
        Some(&dir.file("Kitchen alternate.cabinet.json"))
    );
}
