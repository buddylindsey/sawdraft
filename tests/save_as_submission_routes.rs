#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod input;

use eframe::egui::{self, Event, Key, Modifiers};
use sawdraft::{measure::Length, persistence, ui::DesignerApp};
use std::{cell::Cell, rc::Rc, time::Duration};

fn reveal(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    if !key.starts_with("bookcase.") {
        return;
    }
    for _ in 0..30 {
        input::step(ctx, app, vec![]);
        let Some(view) = app.widget_rects.get("details.viewport").copied() else {
            return;
        };
        let target = app.widget_rects[key];
        if view.contains(target.center()) {
            return;
        }
        input::step(
            ctx,
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(
                        0.,
                        if target.center().y > view.bottom() {
                            -160.
                        } else {
                            160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..6 {
            input::step(ctx, app, vec![]);
        }
    }
}
fn type_active(ctx: &egui::Context, app: &mut DesignerApp, key: &str, text: &str) {
    reveal(ctx, app, key);
    input::click(ctx, app, key);
    input::step(
        ctx,
        app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    command: true,
                    ctrl: true,
                    ..Modifiers::NONE
                },
            },
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            if text.is_empty() {
                Event::Key {
                    key: Key::Backspace,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }
            } else {
                Event::Text(text.into())
            },
        ],
    );
    assert!(ctx.wants_keyboard_input());
}
fn save_as(ctx: &egui::Context, app: &mut DesignerApp) {
    input::step(
        ctx,
        app,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                command: true,
                ctrl: true,
                shift: true,
                ..Modifiers::NONE
            },
        }],
    );
    input::step(
        ctx,
        app,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
}

#[test]
fn shortcut_submits_before_chooser_and_invalid_input_never_opens_it() {
    let dir = files::Scratch::new();
    let path = dir.file("shortcut.json");
    let mut app = input::fixture();
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    let calls = Rc::new(Cell::new(0));
    let observed = calls.clone();
    let destination = path.clone();
    app.set_save_picker(Box::new(move || {
        observed.set(observed.get() + 1);
        Some(destination.clone())
    }));
    let ctx = egui::Context::default();
    type_active(&ctx, &mut app, "design.run_length", "1/");
    save_as(&ctx, &mut app);
    assert_eq!(calls.get(), 0);
    assert!(!path.exists());
    type_active(&ctx, &mut app, "design.run_length", "180 1/2");
    save_as(&ctx, &mut app);
    let shown = input::frame(&ctx, &mut app, vec![], egui::vec2(1600., 1000.));
    assert_eq!(calls.get(), 1, "{shown}");
    assert_eq!(
        persistence::load_project(&path).unwrap().rooms[0].runs[0].length,
        Length::inch(361, 2)
    );
}

#[test]
fn verified_bookcase_requires_source_and_unchanged_source_is_not_a_mutation() {
    let dir = files::Scratch::new();
    let path = dir.file("source.json");
    let fixture = input::fixture();
    let (project, id) = sawdraft::bookcase::add(
        fixture.session.project(),
        "run",
        0,
        Length::whole(60),
        Length::whole(30),
        None,
    )
    .unwrap();
    let project =
        sawdraft::bookcase::set_verification(&project, &id, "Shop drawing".into(), true).unwrap();
    let mut app = DesignerApp::new(project.clone(), None);
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    let ctx = egui::Context::default();
    input::click(&ctx, &mut app, &format!("drawing.{id}"));
    reveal(&ctx, &mut app, "bookcase.verification");
    input::click(&ctx, &mut app, "bookcase.verification");
    type_active(&ctx, &mut app, "bookcase.source", "");
    app.queue_save_as_choice(Some(path.clone()));
    input::step(&ctx, &mut app, vec![]);
    assert!(!path.exists());
    assert_eq!(app.session.project(), &project);
    assert!(app.widget_rects.contains_key("error.bookcase.source"));
    type_active(&ctx, &mut app, "bookcase.source", "Shop drawing");
    app.queue_save_as_choice(Some(path.clone()));
    input::step(&ctx, &mut app, vec![]);
    assert!(path.exists());
    assert_eq!(app.session.project(), &project);
    assert!(!app.session.can_undo());
}
