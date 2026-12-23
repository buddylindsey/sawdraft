#![cfg(feature = "gui")]
//! Issue #37: observable file switching through real menu/shortcut/rescue input.
//! Include the transitive helper tree once (quit -> close -> pending/welcome).
#[path = "support/quit.rs"]
mod support;
use eframe::egui::{Event, Key, Modifiers};
use sawdraft::{
    application::Session, measure::Length, model::BuildState, persistence, ui::RecentProjects,
};
use std::{
    cell::Cell,
    path::Path,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::*;

fn choose(ui: &mut Ui, path: Option<&Path>) -> Rc<Cell<usize>> {
    let path = path.map(Path::to_path_buf);
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    ui.editor().set_save_picker(Box::new(move || {
        count.set(count.get() + 1);
        path.clone()
    }));
    calls
}
fn save_as(ui: &mut Ui, keyboard: bool) -> String {
    if keyboard {
        for pressed in [true, false] {
            ui.frame(
                vec![Event::Key {
                    key: Key::S,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers {
                        ctrl: true,
                        command: true,
                        shift: true,
                        ..Modifiers::NONE
                    },
                }],
                false,
            );
        }
    } else {
        ui.click("file.menu");
        ui.click("save_as");
    }
    ui.settle();
    ui.frame(vec![], false)
}
fn announced(text: &str, path: &Path) {
    assert!(
        text.contains("Now editing"),
        "successful Save As must announce Now editing: {text}"
    );
    assert!(
        text.contains(path.file_name().unwrap().to_str().unwrap()),
        "announcement must name the active destination file: {text}"
    );
    assert!(
        text.contains(path.parent().unwrap().to_str().unwrap()),
        "announcement must identify the destination folder: {text}"
    );
}
fn flush(ui: &mut Ui) {
    // Exercise the normal keyboard Save route after subsequent edits/Undo/Redo.
    for pressed in [true, false] {
        ui.frame(
            vec![Event::Key {
                key: Key::S,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
            }],
            false,
        );
    }
    ui.settle();
    assert!(!ui.editor().session.dirty);
}
fn history(ui: &mut Ui, dir: &Scratch) -> std::path::PathBuf {
    let path = dir.file("recents.json");
    ui.editor().enable_recent_projects(path.clone());
    path
}
fn active_once(history: &Path, destination: &Path) {
    let store = RecentProjects::load(history.to_owned()).unwrap();
    assert_eq!(store.entries()[0].path, destination);
    assert_eq!(
        store
            .entries()
            .iter()
            .filter(|e| e.path == destination)
            .count(),
        1
    );
}

#[test]
fn save_as_announces_destination_and_keeps_history_and_future_writes_in_copy() {
    if isolated("save_as_announces_destination_and_keeps_history_and_future_writes_in_copy") {
        return;
    }
    let mut announcements = Vec::new();
    for direct in [false, true] {
        for keyboard in [false, true] {
            let dir = Scratch::new();
            let source = dir.file("Kitchen original.json");
            let folder =
                dir.file("Renovation plans with a long folder name - north wall alternatives");
            std::fs::create_dir_all(&folder).unwrap();
            let copy = folder.join("Kitchen alternate - wider cabinet for the north wall.json");
            fixture(&source);
            let original = persistence::load_project(&source).unwrap();
            let mut ui = Ui::new(&source, direct);
            let history = history(&mut ui, &dir);
            let identity = ui.editor().session.instance_id();
            let calls = choose(&mut ui, Some(&copy));
            ui.type_width("42"); // deliberately no Enter
            let feedback = save_as(&mut ui, keyboard);
            assert_eq!(calls.get(), 1);
            assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
            assert_eq!(ui.editor().session.instance_id(), identity);
            assert_eq!(ui.editor().session.project().name, original.name);
            saved_width(&copy, 42);
            assert_eq!(persistence::load_project(&source).unwrap(), original);
            active_once(&history, &copy);
            let history_bytes = std::fs::read(&history).unwrap();
            owned(&copy);
            assert!(Session::open_owned(&source).is_ok());

            ui.type_width("44");
            ui.enter();
            flush(&mut ui);
            saved_width(&copy, 44);
            // Physical progress is not undone with geometry, including across Save As.
            let part = ui
                .editor()
                .session
                .design()
                .parts
                .iter()
                .find(|p| p.ready)
                .unwrap()
                .id
                .clone();
            ui.editor()
                .session
                .mark_progress(&part, BuildState::Cut)
                .unwrap();
            let facts = ui.editor().session.project().build_history.clone();
            ui.click("undo");
            assert_eq!(pending::width(ui.editor()), Length::whole(42));
            assert_eq!(ui.editor().session.project().build_history, facts);
            flush(&mut ui);
            saved_width(&copy, 42);
            ui.click("undo");
            assert_eq!(pending::width(ui.editor()), Length::whole(36));
            assert_eq!(ui.editor().session.project().build_history, facts);
            ui.click("redo");
            flush(&mut ui);
            saved_width(&copy, 42);
            assert_eq!(persistence::load_project(&source).unwrap(), original);
            assert_eq!(
                std::fs::read(&history).unwrap(),
                history_bytes,
                "ordinary edits must not reactivate recents"
            );
            // Normal status messages may replace success; Project must still expose identity.
            ui.click("file.menu");
            let details = ui.frame(vec![], false);
            assert!(details.contains(copy.file_name().unwrap().to_str().unwrap()));
            assert!(details.contains(folder.to_str().unwrap()));
            announcements.push((feedback, copy));
        }
    }
    for (feedback, copy) in announcements {
        announced(&feedback, &copy);
    }
}

#[test]
fn cancelled_or_failed_destination_never_announces_a_switch_and_retry_does() {
    if isolated("cancelled_or_failed_destination_never_announces_a_switch_and_retry_does") {
        return;
    }
    let mut announcements = Vec::new();
    for direct in [false, true] {
        for failure in ["cancel", "publication", "ownership"] {
            let dir = Scratch::new();
            let source = dir.file("original.json");
            let copy = dir.file("Kitchen alternate.json");
            fixture(&source);
            let original = std::fs::read(&source).unwrap();
            let mut ui = Ui::new(&source, direct);
            let history = history(&mut ui, &dir);
            let history_before = std::fs::read(&history).unwrap();
            let identity = ui.editor().session.instance_id();
            let mut owner = None;
            if failure == "publication" {
                std::fs::create_dir(&copy).unwrap();
            }
            if failure == "ownership" {
                fixture(&copy);
                owner = Some(Session::open_owned(&copy).unwrap());
            }
            let destination_before = std::fs::read(&copy).ok();
            choose(
                &mut ui,
                if failure == "cancel" {
                    None
                } else {
                    Some(&copy)
                },
            );
            ui.type_width("42");
            let failed = save_as(&mut ui, false);
            assert!(
                !failed.contains("Now editing"),
                "unsuccessful copy must not claim success"
            );
            assert_eq!(ui.editor().session.path.as_ref(), Some(&source));
            assert_eq!(ui.editor().session.instance_id(), identity);
            assert_eq!(pending::width(ui.editor()), Length::whole(42));
            assert_eq!(std::fs::read(&source).unwrap(), original);
            assert_eq!(std::fs::read(&history).unwrap(), history_before);
            assert_eq!(std::fs::read(&copy).ok(), destination_before);
            owned(&source);
            assert!(ui.editor().session.undo());
            assert_eq!(pending::width(ui.editor()), Length::whole(36));
            assert!(ui.editor().session.redo());
            if failure != "cancel" {
                assert!(
                    ui.editor().widget_rects.contains_key("transition.retry"),
                    "destination failure must offer retry"
                );
            }
            drop(owner);
            if failure == "publication" {
                std::fs::remove_dir(&copy).unwrap();
            }
            if failure == "ownership" {
                std::fs::remove_file(&copy).unwrap();
            }
            // Making storage usable does not authorize an implicit retry.
            ui.settle();
            assert!(!copy.exists());
            choose(&mut ui, Some(&copy));
            let feedback = save_as(&mut ui, true);
            saved_width(&copy, 42);
            assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
            active_once(&history, &copy);
            assert_eq!(std::fs::read(&source).unwrap(), original);
            announcements.push((feedback, copy));
        }
    }
    for (feedback, copy) in announcements {
        announced(&feedback, &copy);
    }
}

#[test]
fn rescue_announces_latest_copy_and_clears_close_or_quit_after_failed_attempts() {
    if isolated("rescue_announces_latest_copy_and_clears_close_or_quit_after_failed_attempts") {
        return;
    }
    let mut announcements = Vec::new();
    for (direct, close_project, failed_attempts) in [
        (false, true, false),
        (false, false, false),
        (true, false, false),
        (false, true, true),
        (false, false, true),
        (true, false, true),
    ] {
        let dir = Scratch::new();
        let source = dir.file("failed original.json");
        let copy = dir.file("Kitchen rescued.json");
        fixture(&source);
        let original = std::fs::read(&source).unwrap();
        let mut ui = Ui::new(&source, direct);
        let history = history(&mut ui, &dir);
        let identity = ui.editor().session.instance_id();
        let gate = Gate::install(&mut ui);
        ui.type_width("42");
        if close_project {
            ui.click("file.menu");
            ui.click("close");
        } else {
            ui.close();
        }
        assert_eq!(
            gate.started(&mut ui).cabinet("base").unwrap().2.width,
            Length::whole(42)
        );
        gate.finish(Err("original storage unavailable".into()));
        ui.until("original save must fail", |s, text| {
            text.contains("Couldn't save")
                && s.editor().widget_rects.contains_key("autosave.save_copy")
        });
        assert!(ui.editor().pending_transition().is_some());
        if failed_attempts {
            choose(&mut ui, None);
            ui.click("autosave.save_copy");
            ui.stays();
            assert!(ui.editor().widget_rects.contains_key("autosave.retry"));
            assert_eq!(ui.editor().session.path.as_ref(), Some(&source));
            std::fs::create_dir(&copy).unwrap();
            choose(&mut ui, Some(&copy));
            ui.click("autosave.save_copy");
            assert!(!ui.frame(vec![], false).contains("Now editing"));
            ui.stays();
            owned(&source);
            assert!(ui.editor().widget_rects.contains_key("transition.retry"));
            std::fs::remove_dir(&copy).unwrap();
        }
        // Rescue must publish the current accepted snapshot, not the failed job's 42.
        ui.type_width("44");
        ui.enter();
        if failed_attempts {
            ui.click("transition.retry");
        } else {
            choose(&mut ui, Some(&copy));
            ui.click("autosave.save_copy");
        }
        let feedback = ui.frame(vec![], false);
        ui.stays();
        assert_eq!(
            gate.count(),
            1,
            "alternate rescue must not retry original storage"
        );
        assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
        assert_eq!(ui.editor().session.instance_id(), identity);
        assert!(ui.editor().pending_transition().is_none());
        assert!(ui.editor().session.can_undo());
        saved_width(&copy, 44);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        active_once(&history, &copy);
        owned(&copy);
        ui.settle();
        ui.stays();
        announcements.push((feedback, copy));
    }
    for (feedback, copy) in announcements {
        announced(&feedback, &copy);
    }
}

#[test]
fn late_original_write_cannot_redirect_or_clean_copy_after_announced_switch() {
    if isolated("late_original_write_cannot_redirect_or_clean_copy_after_announced_switch") {
        return;
    }
    let mut announcements = Vec::new();
    for direct in [false, true] {
        let dir = Scratch::new();
        let source = dir.file("original.json");
        let copy = dir.file("Kitchen alternate.json");
        fixture(&source);
        let mut ui = Ui::new(&source, direct);
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        ui.editor().set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let gate = Gate::install(&mut ui);
        ui.type_width("38");
        ui.enter();
        clock.store(1000, Ordering::SeqCst);
        let old = gate.started(&mut ui);
        choose(&mut ui, Some(&copy));
        ui.type_width("42");
        let feedback = save_as(&mut ui, true);
        saved_width(&copy, 42);
        owned(&source);
        owned(&copy);
        ui.type_width("44");
        ui.enter();
        assert!(ui.editor().session.dirty);
        gate.finish(Ok(()));
        // Drive completion until the original reservation is actually released.
        ui.until("old binding must release after completion", |_, _| {
            Session::open_owned(&source).is_ok()
        });
        assert_eq!(persistence::load_project(&source).unwrap(), old);
        assert!(
            ui.editor().session.dirty,
            "old completion cannot acknowledge accepted 44 in copy"
        );
        assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
        saved_width(&copy, 42);
        assert_eq!(gate.count(), 1);
        flush(&mut ui);
        saved_width(&copy, 44);
        assert_eq!(persistence::load_project(&source).unwrap(), old);
        announcements.push((feedback, copy));
    }
    for (feedback, copy) in announcements {
        announced(&feedback, &copy);
    }
}

#[test]
fn save_as_help_explains_autosaved_original_and_copy_before_experimenting() {
    if isolated("save_as_help_explains_autosaved_original_and_copy_before_experimenting") {
        return;
    }
    for direct in [false, true] {
        let dir = Scratch::new();
        let source = dir.file("Kitchen original.json");
        fixture(&source);
        let mut ui = Ui::new(&source, direct);
        let original = std::fs::read(&source).unwrap();
        ui.click("file.menu");
        let target = ui.editor().widget_rects["save_as"].center();
        // Accept visible help or a tooltip on the existing command; no new receipt/API.
        let mut help = String::new();
        for _ in 0..90 {
            help = ui.frame(vec![Event::PointerMoved(target)], false);
        }
        let help = help.to_lowercase();
        assert!(
            help.contains("original")
                && (help.contains("autosav") || help.contains("automatically saved"))
                && help.contains("before")
                && help.contains("experiment"),
            "Save As help must explain that autosaved changes remain in the original and copying comes before experimentation: {help}"
        );
        assert_eq!(std::fs::read(&source).unwrap(), original);
    }
}
