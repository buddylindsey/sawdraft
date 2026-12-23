#![cfg(feature = "gui")]
//! Issue #31's required public, GUI-used preflight seam (not command adapters):
//!
//! application::transitions::{TransitionCommand, TransitionOutcome, TransitionIntent}
//! Command: Leave (preflight only; does not close/open/quit), SaveAs.
//! Outcome: Idle, BlockedInput, ReviewRequired, Saving, Failed(String),
//!          NeedsName, Ready, Cancelled. Derive Debug + PartialEq + Eq.
//! Intent: Clone + Debug + PartialEq + Eq; id and session_id are Uuid,
//!         command is TransitionCommand. This is transient, never Project data.
//!
//! DesignerApp::request_transition(TransitionCommand): queue preflight for show(),
//! using actual active-field submission and the existing autosave worker.
//! DesignerApp::pending_transition() -> Option<TransitionIntent>: owned observation.
//! DesignerApp::transition_outcome() -> TransitionOutcome: owned observation.
//! DesignerApp::take_ready_transition() -> Option<TransitionIntent>: consume once;
//! only a current-Session, fully settled Leave may be returned. Save As executes
//! through its existing entry point and consumes its own intent on success.
//! DesignerApp::cancel_transition(): clear intent, report Cancelled, keep editor.
//! A repeated request retains the first intent; changing Session invalidates it.
//! NeedsName exposes the leave preflight requirement for future command adapters;
//! this test does not require adding their menus or OS window-close behavior.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{
    application::{
        Session,
        transitions::{TransitionCommand, TransitionOutcome},
    },
    measure::Length,
    model::BuildState,
    persistence,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use support::*;

#[test]
fn proposal_review_blocks_save_as_until_apply_and_rejection_allows_fresh_request() {
    for size in sizes() {
        for apply in [false, true] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("copy.json");
            let fresh = dir.file("fresh.json");
            let mut app = fixture();
            let mut candidate = app.session.project().clone();
            candidate.rooms[0].runs[0].cabinets[0].width = Length::whole(42);
            let preview = app.session.preview_project(candidate.clone());
            let part = app
                .session
                .design()
                .parts
                .iter()
                .find(|part| {
                    part.ready
                        && preview
                            .design()
                            .parts
                            .iter()
                            .find(|next| next.id == part.id)
                            .is_some_and(|next| {
                                next.width != part.width || next.length != part.length
                            })
                })
                .expect("width change must affect a real ready part")
                .id
                .clone();
            app.session.mark_progress(&part, BuildState::Cut).unwrap();
            assert!(!app.session.preview_project(candidate).impacts().is_empty());
            app.session.save_as(&source).unwrap();
            let before = app.session.project().clone();
            let bytes = std::fs::read(&source).unwrap();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", "42");
            ui.save_as(&mut app, Some(&copy));
            assert_eq!(app.transition_outcome(), TransitionOutcome::ReviewRequired);
            let intent = app
                .pending_transition()
                .expect("review retains Save As intent");
            assert_eq!(intent.command, TransitionCommand::SaveAs);
            assert_eq!(intent.session_id, app.session.instance_id());
            for _ in 0..3 {
                // Competing/repeated commands cannot replace the review's intent.
                app.request_transition(TransitionCommand::Leave);
                ui.settle(&mut app);
                assert_eq!(app.pending_transition(), Some(intent.clone()));
                assert!(app.take_ready_transition().is_none());
                assert_eq!(app.session.project(), &before);
                assert!(!copy.exists());
                assert_eq!(std::fs::read(&source).unwrap(), bytes);
                assert_owned(&source);
            }
            ui.click(
                &mut app,
                if apply {
                    "preview.apply"
                } else {
                    "preview.cancel"
                },
            );
            if apply {
                until(&ui, &mut app, "reviewed Save As must resume", |a, _| {
                    a.session.path.as_ref() == Some(&copy)
                });
                assert_eq!(
                    persistence::load_project(&copy)
                        .unwrap()
                        .cabinet("base")
                        .unwrap()
                        .2
                        .width,
                    Length::whole(42)
                );
                assert!(!app.session.project().build_history.is_empty());
                assert!(app.pending_transition().is_none());
                assert!(app.take_ready_transition().is_none());
            } else {
                assert_eq!(app.transition_outcome(), TransitionOutcome::Cancelled);
                assert!(app.pending_transition().is_none());
                assert!(app.take_ready_transition().is_none());
                assert_eq!(app.session.project(), &before);
                assert_eq!(app.cabinet_id.as_deref(), Some("base"));
                assert!(!copy.exists());
                ui.save_as(&mut app, Some(&fresh));
                until(
                    &ui,
                    &mut app,
                    "rejection must permit a fresh copy request",
                    |a, _| a.session.path.as_ref() == Some(&fresh),
                );
                assert_eq!(persistence::load_project(&fresh).unwrap(), before);
                assert!(!copy.exists());
            }
        }
    }
}

#[test]
fn one_session_bound_intent_waits_for_latest_state_and_ignores_obsolete_completions() {
    for scenario in ["current", "obsolete-success", "obsolete-failure"] {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let target = dir.file("incoming.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        let initial = app.session.project().clone();
        files::rename(&mut app.session, "Held accepted 36");
        let ui = Ui::new(sizes()[1]);
        let gate = StorageGate::install(&mut app);
        app.request_transition(TransitionCommand::Leave);
        let captured = gate.started(&ui, &mut app);
        assert_eq!(captured.cabinet("base").unwrap().2.width, Length::whole(36));
        let intent = app.pending_transition().expect("one retained intent");
        assert_eq!(intent.session_id, app.session.instance_id());
        assert_eq!(intent.command, TransitionCommand::Leave);
        set_width(&mut app, 42);
        let latest = app.session.project().clone();
        assert_eq!(captured.id, latest.id);
        assert_eq!(captured.revision, latest.revision);
        for _ in 0..3 {
            app.request_transition(TransitionCommand::Leave);
            ui.settle(&mut app);
            assert_eq!(app.pending_transition(), Some(intent.clone()));
            assert_eq!(app.transition_outcome(), TransitionOutcome::Saving);
            assert!(app.take_ready_transition().is_none());
            assert_eq!(gate.count(), 1, "no overlapping write while 36 is held");
            assert_eq!(persistence::load_project(&source).unwrap(), initial);
            assert_owned(&source);
        }
        if scenario == "current" {
            gate.finish(Ok(()));
            let second = gate.started(&ui, &mut app);
            assert_eq!(second, latest);
            assert_eq!(persistence::load_project(&source).unwrap(), captured);
            assert_eq!(gate.count(), 2);
            for _ in 0..3 {
                app.request_transition(TransitionCommand::Leave);
                ui.settle(&mut app);
                assert_eq!(app.pending_transition(), Some(intent.clone()));
                assert_eq!(app.transition_outcome(), TransitionOutcome::Saving);
                assert!(
                    app.take_ready_transition().is_none(),
                    "36-inch completion cannot release 42-inch command"
                );
                assert_owned(&source);
            }
            gate.finish(Ok(()));
            until(
                &ui,
                &mut app,
                "latest publication must release preflight",
                |a, _| a.transition_outcome() == TransitionOutcome::Ready,
            );
            assert_eq!(persistence::load_project(&source).unwrap(), latest);
            assert_eq!(app.take_ready_transition(), Some(intent));
            assert!(
                app.take_ready_transition().is_none(),
                "ready delivery is one-shot"
            );
            assert!(app.pending_transition().is_none());
            assert_owned(&source); // preflight is not a Close adapter
            assert!(app.session.undo());
            assert_eq!(width(&app), Length::whole(36));
        } else {
            let mut incoming = initial.clone();
            incoming.rooms[0].runs[0].cabinets[0].width = Length::whole(40);
            persistence::save_project(&incoming, &target).unwrap();
            app.session.open(&target).unwrap();
            assert_ne!(app.session.instance_id(), intent.session_id);
            assert_eq!(incoming.id, captured.id);
            assert_eq!(incoming.revision, captured.revision);
            ui.settle(&mut app);
            assert!(
                app.pending_transition().is_none(),
                "outgoing intent cannot bind to incoming Session"
            );
            assert!(app.take_ready_transition().is_none());
            let failed = scenario == "obsolete-failure";
            gate.finish(if failed {
                Err("obsolete original failure".into())
            } else {
                Ok(())
            });
            // The old job is the sole remaining owner of source. Successful open
            // proves completion was consumed, without sleeps or a fake clean flag.
            until(&ui, &mut app, "obsolete completion must drain", |_, _| {
                Session::open_owned(&source).is_ok()
            });
            assert!(app.take_ready_transition().is_none());
            assert!(app.pending_transition().is_none());
            assert!(!matches!(
                app.transition_outcome(),
                TransitionOutcome::Failed(_)
            ));
            assert_eq!(app.session.project(), &incoming);
            assert_eq!(app.session.path.as_ref(), Some(&target));
            assert_eq!(persistence::load_project(&target).unwrap(), incoming);
            assert_eq!(
                persistence::load_project(&source).unwrap(),
                if failed { initial } else { captured }
            );
            assert_eq!(gate.count(), 1);
            app.request_transition(TransitionCommand::Leave);
            until(
                &ui,
                &mut app,
                "fresh incoming request must be independent",
                |a, _| a.transition_outcome() == TransitionOutcome::Ready,
            );
            let fresh = app.take_ready_transition().unwrap();
            assert_ne!(fresh.id, intent.id);
            assert_eq!(fresh.session_id, app.session.instance_id());
            assert_owned(&target);
        }
    }
}

#[test]
fn failed_leave_retains_editor_and_ownership_until_retry_or_rescue_clears_intent() {
    for size in sizes() {
        for rescue in [false, true] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("rescued.json");
            let mut app = fixture();
            app.session.save_as(&source).unwrap();
            let bytes = std::fs::read(&source).unwrap();
            let identity = app.session.instance_id();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            set_width(&mut app, 42);
            let accepted = app.session.project().clone();
            let gate = StorageGate::install(&mut app);
            app.request_transition(TransitionCommand::Leave);
            assert_eq!(gate.started(&ui, &mut app), accepted);
            let intent = app.pending_transition().unwrap();
            gate.finish(Err("injected disconnected destination".into()));
            let text = until(
                &ui,
                &mut app,
                "failed leave must remain actionable",
                |a, _| matches!(a.transition_outcome(), TransitionOutcome::Failed(_)),
            );
            assert!(
                text.contains("Couldn't save") && text.contains("Try again"),
                "{text}"
            );
            for _ in 0..3 {
                app.request_transition(TransitionCommand::Leave);
                ui.settle(&mut app);
                assert_eq!(app.pending_transition(), Some(intent.clone()));
                assert!(app.take_ready_transition().is_none());
                assert_eq!(gate.count(), 1, "failure must not spin implicit retries");
                assert_eq!(app.session.project(), &accepted);
                assert_eq!(app.session.instance_id(), identity);
                assert_eq!(app.session.path.as_ref(), Some(&source));
                assert_eq!(app.cabinet_id.as_deref(), Some("base"));
                assert_eq!(std::fs::read(&source).unwrap(), bytes);
                assert_owned(&source);
            }
            if rescue {
                // Exercise the actual failure action and injected native chooser.
                let destination = copy.clone();
                let calls = Arc::new(AtomicUsize::new(0));
                let called = calls.clone();
                app.set_save_picker(Box::new(move || {
                    called.fetch_add(1, Ordering::SeqCst);
                    Some(destination.clone())
                }));
                ui.click(&mut app, "autosave.save_copy");
                until(
                    &ui,
                    &mut app,
                    "rescue cannot require original publication",
                    |a, _| a.session.path.as_ref() == Some(&copy),
                );
                assert_eq!(calls.load(Ordering::SeqCst), 1);
                assert_eq!(gate.count(), 1, "rescue must bypass failed original");
                assert_eq!(persistence::load_project(&copy).unwrap(), accepted);
                assert_eq!(std::fs::read(&source).unwrap(), bytes);
                assert_eq!(app.session.instance_id(), identity);
                assert_owned(&copy);
                assert!(app.pending_transition().is_none());
                assert!(
                    app.take_ready_transition().is_none(),
                    "rescue must never resume the old leave"
                );
                assert_eq!(app.transition_outcome(), TransitionOutcome::Idle);
                ui.settle(&mut app);
                assert_eq!(app.session.path.as_ref(), Some(&copy));
                assert!(app.widget_rects.contains_key("cabinet.width"));
                assert!(app.session.undo());
                assert_eq!(width(&app), Length::whole(36));
                assert!(app.session.redo());
                set_width(&mut app, 44);
                app.request_transition(TransitionCommand::Leave);
                gate.started(&ui, &mut app);
                gate.finish(Ok(()));
                until(
                    &ui,
                    &mut app,
                    "fresh leave must save to rescued copy",
                    |a, _| a.transition_outcome() == TransitionOutcome::Ready,
                );
                assert_eq!(
                    persistence::load_project(&copy)
                        .unwrap()
                        .cabinet("base")
                        .unwrap()
                        .2
                        .width,
                    Length::whole(44)
                );
                assert_eq!(std::fs::read(&source).unwrap(), bytes);
                assert_ne!(app.take_ready_transition().unwrap().id, intent.id);
            } else {
                ui.click(&mut app, "autosave.retry");
                assert_eq!(gate.started(&ui, &mut app), accepted);
                assert_eq!(app.pending_transition(), Some(intent.clone()));
                assert!(app.take_ready_transition().is_none());
                gate.finish(Ok(()));
                until(
                    &ui,
                    &mut app,
                    "explicit retry must settle same intent",
                    |a, _| a.transition_outcome() == TransitionOutcome::Ready,
                );
                assert_eq!(app.take_ready_transition(), Some(intent));
                assert_eq!(persistence::load_project(&source).unwrap(), accepted);
                assert_owned(&source);
            }
        }
    }
}

#[test]
fn edited_untitled_leave_requires_naming_cancellation_is_fresh_and_navigation_stays_guarded() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let destination = dir.file("named.json");
        let incoming_path = dir.file("incoming.json");
        let mut app = fixture();
        let identity = app.session.instance_id();
        let ui = Ui::new(size);
        select_width(&ui, &mut app);
        ui.type_active(&mut app, "cabinet.width", "1/");
        app.request_transition(TransitionCommand::Leave);
        until(
            &ui,
            &mut app,
            "invalid leave input must block preflight",
            |a, _| a.transition_outcome() == TransitionOutcome::BlockedInput,
        );
        let blocked = app.pending_transition().unwrap();
        assert_eq!(blocked.session_id, identity);
        assert_eq!(width(&app), Length::whole(36));
        assert!(app.take_ready_transition().is_none());
        ui.click(&mut app, "transition.fix_input");
        assert!(app.take_ready_transition().is_none());
        ui.type_active(&mut app, "cabinet.width", "42");
        app.request_transition(TransitionCommand::Leave);
        until(
            &ui,
            &mut app,
            "edited untitled leave must require a name",
            |a, _| a.transition_outcome() == TransitionOutcome::NeedsName,
        );
        assert_eq!(
            width(&app),
            Length::whole(42),
            "leave preflight must use real active input submission"
        );
        let first = app.pending_transition().unwrap();
        assert_eq!(
            first, blocked,
            "repair retains the original Session-bound intent"
        );
        assert!(app.session.path.is_none());
        assert!(app.session.dirty);
        assert!(app.take_ready_transition().is_none());
        let accepted = app.session.project().clone();
        app.cancel_transition();
        ui.settle(&mut app);
        assert_eq!(app.transition_outcome(), TransitionOutcome::Cancelled);
        assert!(app.pending_transition().is_none());
        assert_eq!(app.session.instance_id(), identity);
        assert_eq!(app.session.project(), &accepted);
        assert_eq!(app.cabinet_id.as_deref(), Some("base"));
        assert!(app.session.can_undo());
        assert!(!destination.exists());
        app.request_transition(TransitionCommand::Leave);
        until(
            &ui,
            &mut app,
            "cancel permits fresh untitled request",
            |a, _| a.transition_outcome() == TransitionOutcome::NeedsName,
        );
        assert_ne!(app.pending_transition().unwrap().id, first.id);
        // Cancel a completed destination choice, not just the coordinator API.
        ui.save_as(&mut app, None);
        assert_eq!(app.transition_outcome(), TransitionOutcome::Cancelled);
        assert!(app.pending_transition().is_none());
        assert!(app.take_ready_transition().is_none());
        assert_eq!(app.session.project(), &accepted);
        assert!(app.session.path.is_none());
        ui.save_as(&mut app, Some(&destination));
        until(
            &ui,
            &mut app,
            "fresh Save As names retained work",
            |a, _| a.session.path.as_ref() == Some(&destination),
        );
        assert_eq!(persistence::load_project(&destination).unwrap(), accepted);
        assert_owned(&destination);
        // Open and New both consume the common save/input gate.
        persistence::save_project(&accepted, &incoming_path).unwrap();
        set_width(&mut app, 44);
        let outgoing = app.session.project().clone();
        app.queue_open_project(incoming_path.clone());
        until(&ui, &mut app, "Open settles outgoing work", |a, _| {
            a.session.path.as_ref() == Some(&incoming_path)
        });
        assert_eq!(persistence::load_project(&destination).unwrap(), outgoing);
        assert_eq!(app.session.project(), &accepted);
        assert!(!app.widget_rects.contains_key("unsaved.cancel"));
        assert!(!app.session.can_undo());
        let identity = app.session.instance_id();
        set_width(&mut app, 44);
        let dirty = app.session.project().clone();
        ui.click(&mut app, "file.menu");
        ui.click(&mut app, "new");
        assert_eq!(app.session.project(), &dirty);
        assert_eq!(app.session.instance_id(), identity);
        until(&ui, &mut app, "New saves before its naming form", |a, _| {
            a.widget_rects.contains_key("new.cancel")
        });
        assert!(!app.widget_rects.contains_key("unsaved.cancel"));
        ui.click(&mut app, "new.cancel");
        assert!(app.pending_transition().is_none());
        assert!(app.session.can_undo());
        assert_owned(&incoming_path);
        assert_eq!(persistence::load_project(&incoming_path).unwrap(), dirty);
    }
}
