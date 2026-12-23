#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{Event, Key, Modifiers};
use sawdraft::{
    application::transitions::TransitionOutcome,
    measure::Length,
    model::{Room, Run, RunKind},
    persistence,
    ui::DesignerApp,
};
use support::*;

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn blocked_input_preserves_repair_editor_across_escape_actions() {
    for size in sizes() {
        for action in [
            "room",
            "wall",
            "new_room",
            "new_wall",
            "new_island",
            "direct_wall",
            "direct_island",
            "cabinet",
            "delete",
            "Delete",
            "Backspace",
            "close",
            "hide",
            "inspect",
            "plans",
            "preview",
        ] {
            let dir = files::Scratch::new();
            let copy = dir.file("copy.json");
            let mut project = fixture().session.project().clone();
            project.rooms.push(Room::new("Other room"));
            project.rooms[0]
                .runs
                .push(Run::new("Other wall", RunKind::Wall));
            let other_room = project.rooms[1].id.clone();
            let other_run = project.rooms[0].runs[1].id.clone();
            let mut second =
                sawdraft::model::Cabinet::preset(sawdraft::model::CabinetKind::Base, "Other");
            second.id = "other".into();
            second.offset = Length::whole(60);
            project.rooms[0].runs[0].cabinets.push(second);
            let mut app = DesignerApp::new(project, None);
            let ui = Ui::new(size);
            ui.click(&mut app, "drawing.base");
            ui.type_active(&mut app, "cabinet.width", "1/");
            let focus = ui.ctx.memory(|m| m.focused());
            ui.save_as(&mut app, Some(&copy));
            let intent = app.pending_transition();
            let accepted = app.session.project().clone();
            match action {
                "room" | "new_room" => {
                    ui.click(&mut app, "design.room");
                    ui.click(
                        &mut app,
                        &if action == "room" {
                            format!("room.{other_room}")
                        } else {
                            "space.add_room".into()
                        },
                    );
                }
                "wall" | "new_wall" | "new_island" => {
                    ui.click(&mut app, "design.run");
                    ui.click(
                        &mut app,
                        &match action {
                            "wall" => format!("run.{other_run}"),
                            "new_wall" => "space.add_run".into(),
                            _ => "space.add_island".into(),
                        },
                    );
                }
                "direct_wall" => ui.click(&mut app, "space.add_wall_direct"),
                "direct_island" => {
                    ui.click(&mut app, "space.add_options");
                    ui.click(&mut app, "space.add_island_direct");
                }
                "cabinet" => ui.click(&mut app, "drawing.other"),
                "delete" => ui.click(&mut app, "cabinet.delete"),
                "Delete" | "Backspace" => {
                    ui.ctx.memory_mut(|m| {
                        if let Some(id) = m.focused() {
                            m.surrender_focus(id);
                        }
                    });
                    ui.frame(
                        &mut app,
                        vec![key(if action == "Delete" {
                            Key::Delete
                        } else {
                            Key::Backspace
                        })],
                    );
                }
                "close" => ui.click(&mut app, "details.close"),
                "hide" => {
                    ui.click(&mut app, "space.menu");
                    ui.click(&mut app, "panels.details");
                }
                "inspect" => ui.click(&mut app, "cabinet.inspect"),
                "plans" => ui.click(&mut app, "destination.Plans"),
                "preview" => ui.click(&mut app, "drawing.preview"),
                _ => unreachable!(),
            }
            ui.frame(&mut app, vec![key(Key::Escape)]);
            let text = ui.settle(&mut app);
            assert_eq!(app.pending_transition(), intent, "{action}");
            assert_eq!(app.session.project(), &accepted, "{action}");
            assert_eq!(app.cabinet_id.as_deref(), Some("base"), "{action}");
            assert!(
                app.widget_rects.contains_key("cabinet.width"),
                "{action}: {text}"
            );
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            ui.click(&mut app, "transition.fix_input");
            assert_eq!(ui.ctx.memory(|m| m.focused()), focus, "{action}");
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
            ui.frame(&mut app, vec![key(Key::Enter)]);
            until(&ui, &mut app, action, |a, _| {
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
        }
    }
}

#[test]
fn explicit_resolution_releases_navigation_and_deletion_guards() {
    for size in sizes() {
        for resolution in ["transition.keep_previous", "transition.cancel"] {
            for action in ["room", "wall", "delete"] {
                let dir = files::Scratch::new();
                let copy = dir.file("copy.json");
                let mut app = fixture();
                let ui = Ui::new(size);
                ui.click(&mut app, "drawing.base");
                ui.type_active(&mut app, "cabinet.width", "1/");
                ui.save_as(&mut app, Some(&copy));
                ui.click(&mut app, resolution);
                ui.settle(&mut app);
                assert!(app.pending_transition().is_none());
                assert_eq!(copy.exists(), resolution == "transition.keep_previous");
                assert_eq!(width(&app), Length::whole(36));
                match action {
                    "room" => {
                        let count = app.session.project().rooms.len();
                        ui.click(&mut app, "design.room");
                        ui.click(&mut app, "space.add_room");
                        assert_eq!(app.session.project().rooms.len(), count + 1);
                    }
                    "wall" => {
                        let count = app.session.project().rooms[0].runs.len();
                        ui.click(&mut app, "space.add_wall_direct");
                        assert_eq!(app.session.project().rooms[0].runs.len(), count + 1);
                    }
                    "delete" => {
                        ui.click(&mut app, "cabinet.delete");
                        assert!(app.session.project().cabinet("base").is_none());
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

// Scroll the real owning panel before using the shared pointer/text harness.
fn reveal(ui: &Ui, app: &mut DesignerApp, key: &str, viewport: &str) {
    for _ in 0..60 {
        ui.settle(app);
        let target = app.widget_rects[key];
        let view = app.widget_rects[viewport];
        if view.shrink(8.).contains(target.center()) {
            return;
        }
        ui.frame(
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: eframe::egui::MouseWheelUnit::Point,
                    delta: eframe::egui::vec2(
                        0.,
                        if target.center().y > view.center().y {
                            -100.
                        } else {
                            100.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    panic!("could not reveal {key}");
}

#[test]
fn recorded_quantity_errors_remain_submittable_during_save_as() {
    for size in sizes() {
        for correction in [false, true] {
            let dir = files::Scratch::new();
            let copy = dir.file("copy.json");
            let mut app = fixture();
            let part = app
                .session
                .design()
                .parts
                .iter()
                .find(|p| p.ready)
                .unwrap()
                .clone();
            app.session.record_part_quantities(&part.id, 1, 0).unwrap();
            let ui = Ui::new(size);
            ui.click(&mut app, "destination.Plans");
            reveal(&ui, &mut app, "plans.recorded_work", "workshop.viewport");
            ui.click(&mut app, "plans.recorded_work");
            let mut prefix = format!("workshop.progress.{}", part.id);
            if correction {
                let open = format!("{prefix}.correction.open");
                reveal(&ui, &mut app, &open, "workshop.viewport");
                ui.click(&mut app, &open);
                prefix.push_str(".correction");
            }
            let cut = format!("{prefix}.cut");
            let submit = format!("{prefix}.{}", if correction { "correct" } else { "record" });
            reveal(&ui, &mut app, &cut, "workshop.viewport");
            ui.type_active(&mut app, &format!("{prefix}.assembled"), "1");
            ui.type_active(&mut app, &cut, "999");
            let focus = ui.ctx.memory(|m| m.focused());
            ui.click(&mut app, &submit);
            ui.save_as(&mut app, Some(&copy));
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            let intent = app.pending_transition();
            ui.click(&mut app, "workshop.tab.cutting");
            if correction {
                let header = format!("{prefix}.open");
                reveal(&ui, &mut app, &header, "workshop.viewport");
                ui.click(&mut app, &header);
            }
            reveal(&ui, &mut app, "plans.recorded_work", "workshop.viewport");
            ui.click(&mut app, "plans.recorded_work");
            for _ in 0..20 {
                ui.frame(&mut app, vec![]);
            }
            assert!(app.widget_rects.contains_key(&cut));
            reveal(&ui, &mut app, &cut, "workshop.viewport");
            assert_eq!(app.pending_transition(), intent);
            ui.click(&mut app, "transition.fix_input");
            assert_eq!(
                ui.ctx.memory(|m| m.focused()),
                focus,
                "aggregate error must focus the cut field"
            );
            ui.type_active(&mut app, &cut, "1");
            assert_eq!(app.pending_transition(), intent);
            ui.click(&mut app, &submit);
            until(
                &ui,
                &mut app,
                "corrected counts must finish the same Save As",
                |a, _| a.session.path.as_ref() == Some(&copy),
            );
            assert!(app.pending_transition().is_none());
            assert_eq!(
                persistence::load_project(&copy).unwrap().progress[&part.id]
                    .quantities(part.quantity),
                (1, 1)
            );
        }
    }
}

#[test]
fn rejected_drawer_height_survives_layout_replacement_attempt() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let copy = dir.file("copy.json");
        let mut project = fixture().session.project().clone();
        sawdraft::planning::BASE_FRONT_LAYOUTS[0].apply(project.cabinet_mut("base").unwrap());
        let mut app = DesignerApp::new(project, None);
        let ui = Ui::new(size);
        ui.click(&mut app, "drawing.base");
        ui.click(&mut app, "cabinet.drawer_sizes");
        let front_id = app.session.project().cabinet("base").unwrap().2.sections[0].fronts[0]
            .id
            .clone();
        let field = format!("front.{front_id}.height");
        reveal(&ui, &mut app, &field, "details.viewport");
        ui.type_active(&mut app, &field, "1/");
        let focus = ui.ctx.memory(|m| m.focused());
        ui.save_as(&mut app, Some(&copy));
        let intent = app.pending_transition();
        assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
        ui.click(&mut app, "cabinet.fronts");
        if app.widget_rects.contains_key("cabinet.fronts.2") {
            ui.click(&mut app, "cabinet.fronts.2");
        }
        ui.frame(&mut app, vec![key(Key::Escape)]);
        assert_eq!(app.pending_transition(), intent);
        assert_eq!(
            app.session.project().cabinet("base").unwrap().2.sections[0]
                .fronts
                .len(),
            3
        );
        assert!(app.widget_rects.contains_key(&field));
        reveal(&ui, &mut app, &field, "details.viewport");
        ui.click(&mut app, "transition.fix_input");
        assert_eq!(ui.ctx.memory(|m| m.focused()), focus);
        ui.type_active(&mut app, &field, "6");
        ui.frame(&mut app, vec![key(Key::Enter)]);
        until(
            &ui,
            &mut app,
            "repaired drawer must finish the same Save As",
            |a, _| a.session.path.as_ref() == Some(&copy),
        );
        let saved = persistence::load_project(&copy).unwrap();
        assert_eq!(
            saved.cabinet("base").unwrap().2.sections[0].fronts[0].height,
            Some(Length::whole(6))
        );
        assert!(app.pending_transition().is_none());
    }
}

#[test]
fn hidden_recorded_quantity_errors_reveal_owning_ancestors() {
    for size in sizes() {
        for hide in ["correction", "parent", "both"] {
            let correction = true;
            let dir = files::Scratch::new();
            let copy = dir.file("copy.json");
            let mut app = fixture();
            let part = app
                .session
                .design()
                .parts
                .iter()
                .find(|p| p.ready)
                .unwrap()
                .clone();
            app.session.record_part_quantities(&part.id, 1, 0).unwrap();
            let ui = Ui::new(size);
            ui.click(&mut app, "destination.Plans");
            reveal(&ui, &mut app, "plans.recorded_work", "workshop.viewport");
            ui.click(&mut app, "plans.recorded_work");
            let mut prefix = format!("workshop.progress.{}", part.id);
            if correction {
                let open = format!("{prefix}.correction.open");
                reveal(&ui, &mut app, &open, "workshop.viewport");
                ui.click(&mut app, &open);
                prefix.push_str(".correction");
            }
            let cut = format!("{prefix}.cut");
            let submit = format!("{prefix}.{}", if correction { "correct" } else { "record" });
            reveal(&ui, &mut app, &cut, "workshop.viewport");
            ui.type_active(&mut app, &format!("{prefix}.assembled"), "1");
            ui.type_active(&mut app, &cut, "999");
            let focus = ui.ctx.memory(|m| m.focused());
            ui.click(&mut app, &submit);
            if hide != "parent" {
                let header = format!("{prefix}.open");
                reveal(&ui, &mut app, &header, "workshop.viewport");
                ui.click(&mut app, &header);
            }
            if hide != "correction" {
                reveal(&ui, &mut app, "plans.recorded_work", "workshop.viewport");
                ui.click(&mut app, "plans.recorded_work");
            }
            for _ in 0..20 {
                ui.frame(&mut app, vec![]);
            }
            assert!(
                !app.widget_rects.contains_key(&cut),
                "fixture must hide the rejected field"
            );
            ui.save_as(&mut app, Some(&copy));
            assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
            let intent = app.pending_transition();
            assert!(!copy.exists());
            for _ in 0..20 {
                ui.frame(&mut app, vec![]);
            }
            assert!(app.widget_rects.contains_key(&cut));
            reveal(&ui, &mut app, &cut, "workshop.viewport");
            assert_eq!(app.pending_transition(), intent);
            ui.click(&mut app, "transition.fix_input");
            assert_eq!(
                ui.ctx.memory(|m| m.focused()),
                focus,
                "aggregate error must focus the cut field"
            );
            ui.type_active(&mut app, &cut, "1");
            assert_eq!(app.pending_transition(), intent);
            ui.click(&mut app, &submit);
            until(
                &ui,
                &mut app,
                "corrected counts must finish the same Save As",
                |a, _| a.session.path.as_ref() == Some(&copy),
            );
            assert!(app.pending_transition().is_none());
            assert_eq!(
                persistence::load_project(&copy).unwrap().progress[&part.id]
                    .quantities(part.quantity),
                (1, 1)
            );
            let header = format!("{prefix}.open");
            reveal(&ui, &mut app, &header, "workshop.viewport");
            ui.click(&mut app, &header);
            for _ in 0..20 {
                ui.frame(&mut app, vec![]);
            }
            assert!(
                !app.widget_rects.contains_key(&cut),
                "resolved correction must collapse normally"
            );
        }
    }
}
