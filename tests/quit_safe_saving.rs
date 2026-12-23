#![cfg(feature = "gui")]
#[path = "support/quit.rs"]
mod support;
use sawdraft::{
    application::transitions::TransitionOutcome, measure::Length, model::BuildState, persistence,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use support::*;

#[test]
fn native_quit_submits_active_width_before_timer_and_exits_once() {
    if isolated("native_quit_submits_active_width_before_timer_and_exits_once") {
        return;
    }
    for direct in [false, true] {
        let dir = Scratch::new();
        let path = dir.file("primary.json");
        fixture(&path);
        let mut ui = Ui::new(&path, direct);
        let gate = Gate::install(&mut ui);
        ui.type_width("42");
        assert_eq!(pending::width(ui.editor()), Length::whole(36));
        ui.close();
        ui.stays();
        let p = gate.started(&mut ui);
        assert_eq!(p.cabinet("base").unwrap().2.width, Length::whole(42));
        assert_eq!(pending::width(ui.editor()), Length::whole(42));
        saved_width(&path, 36);
        owned(&path);
        gate.finish(Ok(()));
        ui.exited_once();
        saved_width(&path, 42);
        assert_eq!(gate.count(), 1);
    }
}

#[test]
fn repeated_quit_waits_for_old_and_latest_writes_even_when_clean() {
    if isolated("repeated_quit_waits_for_old_and_latest_writes_even_when_clean") {
        return;
    }
    for direct in [false, true] {
        for clean in [true, false] {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            fixture(&path);
            let mut ui = Ui::new(&path, direct);
            let gate = Gate::install(&mut ui);
            let clock = Arc::new(AtomicU64::new(0));
            let now = clock.clone();
            ui.editor().set_autosave_clock(Box::new(move || {
                Duration::from_millis(now.load(Ordering::SeqCst))
            }));
            let mut candidate = ui.editor().session.project().clone();
            candidate.name = "held write".into();
            let e = ui.editor();
            e.session
                .apply(e.session.preview_project(candidate))
                .unwrap();
            clock.store(1000, Ordering::SeqCst);
            let old = gate.started(&mut ui);
            saved_width(&path, 36);
            if clean {
                // Reopen the saved snapshot through Session while the window retains its older worker.
                ui.editor().session.open(&path).unwrap();
                assert!(!ui.editor().session.dirty);
            } else {
                ui.type_width("42");
            }
            let identity = ui.editor().session.instance_id();
            ui.close();
            ui.stays();
            let intent = ui
                .editor()
                .pending_transition()
                .expect("Quit must retain a shared intent");
            let latest = ui.editor().session.project().clone();
            let bytes = std::fs::read(&path).unwrap();
            let frames = ui.frames;
            for _ in 0..4 {
                let start = Instant::now();
                ui.close();
                ui.settle();
                assert!(
                    start.elapsed() < Duration::from_secs(3),
                    "Quit blocked the GUI on storage"
                );
                ui.stays();
                assert_eq!(ui.editor().pending_transition(), Some(intent.clone()));
                assert_eq!(ui.editor().session.instance_id(), identity);
                owned(&path);
                assert_eq!(gate.count(), 1);
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
            }
            assert!(ui.frames >= frames + 20);
            gate.finish(Ok(()));
            assert_eq!(gate.started(&mut ui), latest);
            assert_eq!(persistence::load_project(&path).unwrap(), old);
            ui.settle();
            ui.stays();
            owned(&path);
            gate.finish(Ok(()));
            ui.exited_once();
            assert_eq!(persistence::load_project(&path).unwrap(), latest);
            assert_eq!(gate.count(), 2);
        }
    }
}

#[test]
fn quit_invalid_input_and_proposals_require_explicit_resolution() {
    if isolated("quit_invalid_input_and_proposals_require_explicit_resolution") {
        return;
    }
    for direct in [false, true] {
        for mode in ["fix", "previous", "cancel", "apply", "reject"] {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            fixture(&path);
            let mut ui = Ui::new(&path, direct);
            let proposal = matches!(mode, "apply" | "reject");
            if proposal {
                let e = ui.editor();
                let mut candidate = e.session.project().clone();
                candidate.rooms[0].runs[0].cabinets[0].width = Length::whole(42);
                let preview = e.session.preview_project(candidate);
                let part = e
                    .session
                    .design()
                    .parts
                    .iter()
                    .find(|p| {
                        p.ready
                            && preview.design().parts.iter().any(|n| {
                                n.id == p.id && (n.width != p.width || n.length != p.length)
                            })
                    })
                    .unwrap()
                    .id
                    .clone();
                e.session.mark_progress(&part, BuildState::Cut).unwrap();
                e.session.save().unwrap();
            }
            let before = ui.editor().session.project().clone();
            let bytes = std::fs::read(&path).unwrap();
            ui.type_width(if proposal { "42" } else { "1/" });
            let focus = ui.ctx.memory(|m| m.focused()).unwrap();
            ui.close();
            ui.stays();
            ui.settle();
            ui.stays();
            assert_eq!(
                ui.editor().transition_outcome(),
                if proposal {
                    TransitionOutcome::ReviewRequired
                } else {
                    TransitionOutcome::BlockedInput
                }
            );
            assert_eq!(ui.editor().session.project(), &before);
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            owned(&path);
            match mode {
                "fix" => {
                    ui.click("transition.fix_input");
                    assert_eq!(ui.ctx.memory(|m| m.focused()), Some(focus));
                    ui.type_width("42");
                    ui.enter();
                }
                "previous" => ui.click("transition.keep_previous"),
                "apply" => ui.click("preview.apply"),
                "cancel" | "reject" => {
                    ui.click(if proposal {
                        "preview.cancel"
                    } else {
                        "transition.cancel"
                    });
                    ui.settle();
                    ui.stays();
                    assert!(ui.editor().pending_transition().is_none());
                    assert_eq!(ui.editor().session.project(), &before);
                    ui.type_width("36");
                    ui.enter();
                    ui.close();
                }
                _ => unreachable!(),
            }
            ui.exited_once();
            saved_width(
                &path,
                if matches!(mode, "fix" | "apply") {
                    42
                } else {
                    36
                },
            );
            if mode == "apply" {
                assert!(
                    !persistence::load_project(&path)
                        .unwrap()
                        .build_history
                        .is_empty()
                );
            }
        }
    }
}

#[test]
fn quit_failure_retry_copy_rescue_and_untitled_naming_preserve_work() {
    if isolated("quit_failure_retry_copy_rescue_and_untitled_naming_preserve_work") {
        return;
    }
    for direct in [false, true] {
        for mode in ["retry", "rescue", "untitled"] {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            let copy = dir.file("copy.json");
            fixture(&path);
            let mut ui = Ui::new(&path, direct);
            let bytes = std::fs::read(&path).unwrap();
            if mode == "untitled" {
                *ui.editor() = pending::fixture();
                let calls = Arc::new(AtomicUsize::new(0));
                let count = calls.clone();
                let target = copy.clone();
                ui.editor().set_save_picker(Box::new(move || {
                    if count.fetch_add(1, Ordering::SeqCst) == 0 {
                        None
                    } else {
                        Some(target.clone())
                    }
                }));
                ui.type_width("42");
                ui.close();
                ui.stays();
                ui.until("edited untitled Quit must ask for a name", |_, _| {
                    calls.load(Ordering::SeqCst) == 1
                });
                ui.settle();
                ui.stays();
                assert!(ui.editor().pending_transition().is_none());
                assert!(ui.editor().session.path.is_none());
                assert_eq!(pending::width(ui.editor()), Length::whole(42));
                assert!(ui.editor().session.can_undo());
                assert!(!copy.exists());
                ui.close();
                ui.exited_once();
                assert_eq!(calls.load(Ordering::SeqCst), 2);
                saved_width(&copy, 42);
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
                continue;
            }
            let gate = Gate::install(&mut ui);
            ui.type_width("42");
            ui.close();
            ui.stays();
            let accepted = gate.started(&mut ui);
            gate.finish(Err("injected unavailable storage".into()));
            ui.until("failed Quit must offer repair choices", |s, text| {
                text.contains("Couldn't save")
                    && s.editor().widget_rects.contains_key("autosave.retry")
                    && s.editor().widget_rects.contains_key("autosave.save_copy")
            });
            ui.stays();
            let intent = ui.editor().pending_transition();
            ui.close();
            ui.settle();
            ui.stays();
            owned(&path);
            assert_eq!(gate.count(), 1);
            assert_eq!(ui.editor().pending_transition(), intent);
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            if mode == "retry" {
                ui.click("autosave.retry");
                assert_eq!(gate.started(&mut ui), accepted);
                gate.finish(Ok(()));
                ui.exited_once();
                saved_width(&path, 42);
            } else {
                let target = copy.clone();
                ui.editor()
                    .set_save_picker(Box::new(move || Some(target.clone())));
                ui.click("autosave.save_copy");
                ui.settle();
                ui.stays();
                assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
                assert!(ui.editor().pending_transition().is_none());
                assert!(ui.editor().session.can_undo());
                assert_eq!(persistence::load_project(&copy).unwrap(), accepted);
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
                owned(&copy);
                assert!(sawdraft::application::Session::open_owned(&path).is_ok());
                // Rescue cancels only the old Quit; a later close still works and saves new edits.
                ui.type_width("44");
                ui.close();
                ui.stays();
                assert_eq!(
                    gate.started(&mut ui).cabinet("base").unwrap().2.width,
                    Length::whole(44)
                );
                gate.finish(Ok(()));
                ui.exited_once();
                saved_width(&copy, 44);
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
            }
        }
    }
}
