#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{application::transitions::TransitionOutcome, persistence};
use support::*;

#[test]
fn failed_copy_waits_for_explicit_choice_and_can_use_another_destination() {
    let dir = files::Scratch::new();
    let source = dir.file("source.json");
    let missing = dir.0.join("missing");
    let failed = missing.join("copy.json");
    let rescue = dir.file("rescue.json");
    let mut app = fixture();
    app.session.save_as(&source).unwrap();
    let original = std::fs::read(&source).unwrap();
    set_width(&mut app, 42);
    let accepted = app.session.project().clone();
    let ui = Ui::new(sizes()[0]);
    ui.save_as(&mut app, Some(&failed));
    assert!(matches!(
        app.transition_outcome(),
        TransitionOutcome::Failed(_)
    ));
    let intent = app.pending_transition().unwrap();
    assert_owned(&source);
    std::fs::create_dir(&missing).unwrap();
    ui.settle(&mut app);
    assert!(!failed.exists(), "failure must not retry without consent");
    assert_eq!(app.pending_transition(), Some(intent));
    ui.save_as(&mut app, Some(&rescue));
    assert_eq!(app.session.path.as_ref(), Some(&rescue));
    assert_eq!(persistence::load_project(&rescue).unwrap(), accepted);
    assert_eq!(std::fs::read(&source).unwrap(), original);
    assert!(!failed.exists());
    assert_owned(&rescue);
    assert!(app.pending_transition().is_none());
    assert_eq!(app.transition_outcome(), TransitionOutcome::Idle);
}

#[test]
fn editing_after_destination_failure_requires_explicit_retry() {
    use eframe::egui::{Event, Key, Modifiers};
    use sawdraft::measure::Length;
    for size in sizes() {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let missing = dir.0.join("missing");
        let copy = missing.join("copy.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        let original = std::fs::read(&source).unwrap();
        let ui = Ui::new(size);
        select_width(&ui, &mut app);
        ui.save_as(&mut app, Some(&copy));
        assert!(matches!(
            app.transition_outcome(),
            TransitionOutcome::Failed(_)
        ));
        let intent = app.pending_transition();
        std::fs::create_dir(&missing).unwrap();
        ui.type_active(&mut app, "cabinet.width", "42");
        ui.frame(
            &mut app,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        ui.settle(&mut app);
        assert_eq!(width(&app), Length::whole(42));
        assert!(!copy.exists(), "editing cannot authorize destination retry");
        assert_eq!(app.session.path.as_ref(), Some(&source));
        assert_eq!(app.pending_transition(), intent);
        assert!(matches!(
            app.transition_outcome(),
            TransitionOutcome::Failed(_)
        ));
        assert_owned(&source);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        ui.click(&mut app, "transition.retry");
        assert_eq!(app.session.path.as_ref(), Some(&copy));
        assert_eq!(
            persistence::load_project(&copy).unwrap(),
            *app.session.project()
        );
        assert!(app.pending_transition().is_none());
    }
}

#[test]
fn selecting_another_cabinet_cannot_resolve_rejected_transition_input() {
    use sawdraft::{
        application::transitions::TransitionCommand,
        measure::Length,
        model::{Cabinet, CabinetKind},
    };
    for size in sizes() {
        for command in [TransitionCommand::SaveAs, TransitionCommand::Leave] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("copy.json");
            let mut app = fixture();
            let mut candidate = app.session.project().clone();
            let mut other = Cabinet::preset(CabinetKind::Base, "Other");
            other.id = "other".into();
            other.offset = Length::whole(60);
            candidate.rooms[0].runs[0].cabinets.push(other);
            app.session
                .apply(app.session.preview_project(candidate))
                .unwrap();
            app.session.save_as(&source).unwrap();
            let ui = Ui::new(size);
            ui.click(&mut app, "drawing.base");
            ui.type_active(&mut app, "cabinet.width", "1/");
            if command == TransitionCommand::SaveAs {
                ui.save_as(&mut app, Some(&copy));
            } else {
                app.request_transition(command);
                ui.settle(&mut app);
            }
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            let intent = app.pending_transition();
            ui.click(&mut app, "drawing.other");
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            assert_eq!(app.pending_transition(), intent);
            assert!(app.take_ready_transition().is_none());
            assert!(!copy.exists());
            assert_eq!(width(&app), Length::whole(36));
            assert_eq!(app.cabinet_id.as_deref(), Some("base"));
            ui.click(&mut app, "transition.keep_previous");
            if command == TransitionCommand::SaveAs {
                assert_eq!(app.session.path.as_ref(), Some(&copy));
            } else {
                assert!(app.take_ready_transition().is_some());
            }
        }
    }
}

#[test]
fn blocked_input_preserves_editor_through_close_navigation_and_history() {
    use eframe::egui::{Event, Key, Modifiers};
    use sawdraft::{measure::Length, ui::Destination};
    for size in sizes() {
        for control in ["details.close", "destination.Plans", "undo", "redo"] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("copy.json");
            let mut app = fixture();
            // Both history actions are available before the unresolved input.
            files::rename(&mut app.session, "Accepted name");
            files::rename(&mut app.session, "Later name");
            assert!(app.session.undo());
            assert!(app.session.can_undo() && app.session.can_redo());
            app.session.save_as(&source).unwrap();
            let accepted = app.session.project().clone();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", "1/");
            let focus = ui.ctx.memory(|m| m.focused()).unwrap();
            ui.save_as(&mut app, Some(&copy));
            let intent = app.pending_transition().unwrap();
            ui.click(&mut app, control);
            assert!(!app.activated_controls.contains(control));
            assert_eq!(app.destination, Destination::Design);
            assert_eq!(app.session.project(), &accepted);
            assert_eq!(app.pending_transition(), Some(intent.clone()));
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            assert!(ui.settle(&mut app).contains("Not applied: 1/"));
            assert!(app.widget_rects.contains_key("cabinet.width"));
            assert!(!copy.exists());
            ui.click(&mut app, "transition.fix_input");
            assert_eq!(ui.ctx.memory(|m| m.focused()), Some(focus));
            assert_eq!(app.pending_transition(), Some(intent));
            // No field click or new transition request: repair the original intent.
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
            ui.frame(
                &mut app,
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
            until(
                &ui,
                &mut app,
                "repair must resume the same Save As",
                |a, _| a.session.path.as_ref() == Some(&copy),
            );
            assert_eq!(width(&app), Length::whole(42));
            assert_eq!(
                persistence::load_project(&copy)
                    .unwrap()
                    .cabinet("base")
                    .unwrap()
                    .2
                    .width,
                Length::whole(42)
            );
            assert!(app.pending_transition().is_none());
            assert_owned(&copy);
        }
    }
}
