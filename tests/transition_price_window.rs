#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{application::transitions::TransitionOutcome, persistence, ui::DesignerApp};
use support::*;

fn title_click(ui: &Ui, app: &mut DesignerApp, close: bool) {
    ui.settle(app);
    let rect = egui::containers::AreaState::load(&ui.ctx, egui::Id::new("Enter prices"))
        .unwrap()
        .rect();
    // Native egui title buttons sit inside the frame's top corners.
    let pos = egui::pos2(
        if close {
            rect.right() - 17.
        } else {
            rect.left() + 17.
        },
        rect.top() + 17.,
    );
    for pressed in [true, false] {
        ui.frame(
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    for _ in 0..20 {
        ui.frame(app, vec![]);
    }
}
#[test]
fn pending_price_keeps_window_open_expanded_and_repairable() {
    for size in sizes() {
        for close in [true, false] {
            for resolution in ["fix", "previous", "cancel"] {
                let dir = files::Scratch::new();
                let copy = dir.file("prices.json");
                let mut app = fixture();
                let ui = Ui::new(size);
                ui.click(&mut app, "destination.Shopping");
                ui.click(&mut app, "project.catalog");
                let field = app
                    .widget_rects
                    .keys()
                    .find(|k| k.starts_with("shopping.price.stock."))
                    .unwrap()
                    .clone();
                ui.type_active(&mut app, &field, "1/");
                let focus = ui.ctx.memory(|m| m.focused());
                ui.save_as(&mut app, Some(&copy));
                assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
                let intent = app.pending_transition();
                let accepted = app.session.project().clone();
                title_click(&ui, &mut app, close);
                assert!(
                    app.widget_rects.contains_key(&field),
                    "window hid rejected price: close={close} {size:?}"
                );
                assert_eq!(app.pending_transition(), intent);
                assert_eq!(app.session.project(), &accepted);
                assert!(!copy.exists());
                match resolution {
                    "fix" => {
                        ui.click(&mut app, "transition.fix_input");
                        assert_eq!(ui.ctx.memory(|m| m.focused()), focus);
                        ui.type_active(&mut app, &field, "12.34");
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
                            "price repair completes same destination",
                            |a, _| a.session.path.as_ref() == Some(&copy),
                        );
                        let saved = persistence::load_project(&copy).unwrap();
                        let id = field.strip_prefix("shopping.price.stock.").unwrap();
                        assert_eq!(
                            saved
                                .stocks
                                .iter()
                                .find(|s| s.id == id)
                                .unwrap()
                                .price_cents,
                            Some(1234)
                        );
                    }
                    "previous" => ui.click(&mut app, "transition.keep_previous"),
                    "cancel" => ui.click(&mut app, "transition.cancel"),
                    _ => unreachable!(),
                }
                ui.settle(&mut app);
                assert!(app.pending_transition().is_none());
                assert_eq!(copy.exists(), resolution != "cancel");
                title_click(&ui, &mut app, close);
                assert!(
                    !app.widget_rects.contains_key(&field),
                    "window control must work after {resolution}, close={close}"
                );
            }
        }
    }
}

#[test]
fn closed_rejected_price_window_restores_owning_editor() {
    for size in sizes() {
        for close in [true, false] {
            for resolution in ["fix", "previous", "cancel"] {
                let dir = files::Scratch::new();
                let copy = dir.file("prices.json");
                let mut app = fixture();
                let ui = Ui::new(size);
                ui.click(&mut app, "destination.Shopping");
                ui.click(&mut app, "project.catalog");
                let field = app
                    .widget_rects
                    .keys()
                    .find(|k| k.starts_with("shopping.price.stock."))
                    .unwrap()
                    .clone();
                ui.type_active(&mut app, &field, "1/");
                let focus = ui.ctx.memory(|m| m.focused());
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
                if close {
                    title_click(&ui, &mut app, true);
                } else {
                    ui.click(&mut app, "shopping.prices.close");
                }
                ui.settle(&mut app);
                assert!(
                    !app.widget_rects.contains_key(&field),
                    "fixture must close rejected price editor"
                );
                ui.save_as(&mut app, Some(&copy));
                assert_eq!(app.transition_outcome(), TransitionOutcome::BlockedInput);
                let intent = app.pending_transition();
                let accepted = app.session.project().clone();
                ui.settle(&mut app);
                assert!(
                    app.widget_rects.contains_key(&field),
                    "window hid rejected price: close={close} {size:?}"
                );
                assert_eq!(app.pending_transition(), intent);
                assert_eq!(app.session.project(), &accepted);
                assert!(!copy.exists());
                match resolution {
                    "fix" => {
                        ui.click(&mut app, "transition.fix_input");
                        assert_eq!(ui.ctx.memory(|m| m.focused()), focus);
                        ui.type_active(&mut app, &field, "12.34");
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
                            "price repair completes same destination",
                            |a, _| a.session.path.as_ref() == Some(&copy),
                        );
                        let saved = persistence::load_project(&copy).unwrap();
                        let id = field.strip_prefix("shopping.price.stock.").unwrap();
                        assert_eq!(
                            saved
                                .stocks
                                .iter()
                                .find(|s| s.id == id)
                                .unwrap()
                                .price_cents,
                            Some(1234)
                        );
                    }
                    "previous" => ui.click(&mut app, "transition.keep_previous"),
                    "cancel" => ui.click(&mut app, "transition.cancel"),
                    _ => unreachable!(),
                }
                ui.settle(&mut app);
                assert!(app.pending_transition().is_none());
                assert_eq!(copy.exists(), resolution != "cancel");
                title_click(&ui, &mut app, close);
                assert!(
                    !app.widget_rects.contains_key(&field),
                    "window control must work after {resolution}, close={close}"
                );
            }
        }
    }
}
