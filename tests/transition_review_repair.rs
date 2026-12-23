#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{Event, Key, Modifiers};
use sawdraft::{
    application::transitions::TransitionOutcome, measure::Length, model::BuildState, persistence,
};
use support::*;

#[test]
fn proposal_application_preserves_other_rejected_measurements_and_save_as_intent() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let copy = dir.file("reviewed-copy.json");
        let mut project = fixture().session.project().clone();
        project.revision = 0; // Exercise ordinary revision changes as well as the locked saturated-ID cases.
        let mut app = sawdraft::ui::DesignerApp::new(project, None);
        app.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
        let mut candidate = app.session.project().clone();
        candidate.cabinet_mut("base").unwrap().width = Length::whole(42);
        let preview = app.session.preview_project(candidate);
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
                        .is_some_and(|next| next.width != part.width || next.length != part.length)
            })
            .unwrap()
            .id
            .clone();
        app.session.mark_progress(&part, BuildState::Cut).unwrap();
        let ui = Ui::new(size);
        select_width(&ui, &mut app);
        ui.type_active(&mut app, "cabinet.width", "1/");
        ui.type_active(&mut app, "cabinet.depth", "1/");
        let depth_focus = ui.ctx.memory(|m| m.focused());
        ui.save_as(&mut app, Some(&copy));
        assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
        let intent = app.pending_transition();
        assert!(app.widget_rects.contains_key("error.cabinet.width"));
        assert!(app.widget_rects.contains_key("error.cabinet.depth"));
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
        assert_eq!(app.transition_outcome(), TransitionOutcome::ReviewRequired);
        assert_eq!(width(&app), Length::whole(36));
        assert_eq!(app.pending_transition(), intent);
        assert!(!copy.exists());
        ui.click(&mut app, "preview.apply");
        assert_eq!(
            width(&app),
            Length::whole(42),
            "review must remain actionable"
        );
        assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
        assert_eq!(app.pending_transition(), intent);
        assert!(app.widget_rects.contains_key("error.cabinet.depth"));
        assert!(!copy.exists(), "unresolved depth still blocks publication");
        ui.click(&mut app, "transition.fix_input");
        assert_eq!(ui.ctx.memory(|m| m.focused()), depth_focus);
        ui.type_active(&mut app, "cabinet.depth", "25");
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
        if app.transition_outcome() == TransitionOutcome::ReviewRequired {
            assert_eq!(app.pending_transition(), intent);
            assert!(!copy.exists());
            ui.click(&mut app, "preview.apply");
        }
        until(
            &ui,
            &mut app,
            "both repairs must complete the original destination",
            |a, _| a.session.path.as_ref() == Some(&copy),
        );
        let saved = persistence::load_project(&copy).unwrap();
        let cabinet = saved.cabinet("base").unwrap().2;
        assert_eq!(cabinet.width, Length::whole(42));
        assert_eq!(cabinet.depth, Length::whole(25));
        assert!(!saved.build_history.is_empty());
        assert!(app.pending_transition().is_none());
    }
}

#[test]
fn first_save_as_proposal_preserves_preexisting_rejected_depth() {
    for size in sizes() {
        for keep_previous in [false, true] {
            let dir = files::Scratch::new();
            let copy = dir.file("reviewed-copy.json");
            let mut project = fixture().session.project().clone();
            project.revision = 0; // Exercise ordinary revision changes as well as the locked saturated-ID cases.
            let mut app = sawdraft::ui::DesignerApp::new(project, None);
            app.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
            let mut candidate = app.session.project().clone();
            candidate.cabinet_mut("base").unwrap().width = Length::whole(42);
            let preview = app.session.preview_project(candidate);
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
                .unwrap()
                .id
                .clone();
            app.session.mark_progress(&part, BuildState::Cut).unwrap();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.depth", "1/");
            let depth_focus = ui.ctx.memory(|m| m.focused());
            ui.type_active(&mut app, "cabinet.width", "42");
            ui.save_as(&mut app, Some(&copy));
            let intent = app.pending_transition();
            assert_eq!(app.transition_outcome(), TransitionOutcome::ReviewRequired);
            assert_eq!(width(&app), Length::whole(36));
            assert_eq!(app.pending_transition(), intent);
            assert!(!copy.exists());
            ui.click(&mut app, "preview.apply");
            assert_eq!(
                width(&app),
                Length::whole(42),
                "review must remain actionable"
            );
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            assert_eq!(app.pending_transition(), intent);
            assert!(app.widget_rects.contains_key("error.cabinet.depth"));
            assert!(!copy.exists(), "unresolved depth still blocks publication");
            if keep_previous {
                ui.click(&mut app, "transition.keep_previous");
            } else {
                ui.click(&mut app, "transition.fix_input");
                assert_eq!(ui.ctx.memory(|m| m.focused()), depth_focus);
                ui.type_active(&mut app, "cabinet.depth", "25");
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
                if app.transition_outcome() == TransitionOutcome::ReviewRequired {
                    assert_eq!(app.pending_transition(), intent);
                    assert!(!copy.exists());
                    ui.click(&mut app, "preview.apply");
                }
            }
            until(
                &ui,
                &mut app,
                "both repairs must complete the original destination",
                |a, _| a.session.path.as_ref() == Some(&copy),
            );
            let saved = persistence::load_project(&copy).unwrap();
            let cabinet = saved.cabinet("base").unwrap().2;
            assert_eq!(cabinet.width, Length::whole(42));
            assert_eq!(
                cabinet.depth,
                Length::whole(if keep_previous { 24 } else { 25 })
            );
            assert!(!saved.build_history.is_empty());
            assert!(app.pending_transition().is_none());
        }
    }
}
