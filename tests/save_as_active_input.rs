#![cfg(feature = "gui")]
//! Exercise the GUI's injected Save As chooser while real TextEdit input still
//! has focus. No Enter, synthetic focus loss, or test-only field mutation.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod input;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use sawdraft::{
    application::Session, measure::Length, model::BuildState, persistence, ui::DesignerApp,
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

struct Ui {
    ctx: egui::Context,
    size: Vec2,
}
impl Ui {
    fn new(size: Vec2) -> Self {
        Self {
            ctx: egui::Context::default(),
            size,
        }
    }
    fn frame(&self, app: &mut DesignerApp, events: Vec<Event>) -> String {
        // RawInput's default clock advances from the context's previous frame;
        // all helpers use this same clock, never resetting time to zero.
        input::frame(&self.ctx, app, events, self.size)
    }
    fn settle(&self, app: &mut DesignerApp) -> String {
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut text = String::new();
        for _ in 0..4 {
            text = self.frame(app, vec![]);
        }
        while app.report_work_pending() {
            assert!(Instant::now() < deadline, "report did not settle");
            std::thread::yield_now();
            text = self.frame(app, vec![]);
        }
        text
    }
    fn click(&self, app: &mut DesignerApp, key: &str) {
        self.settle(app);
        for _ in 0..30 {
            let target = *app
                .widget_rects
                .get(key)
                .unwrap_or_else(|| panic!("Missing {key}: {:?}", app.widget_rects.keys()));
            let viewport = if key.starts_with("shopping.price.") {
                app.widget_rects
                    .get("shopping.prices.viewport")
                    .or_else(|| app.widget_rects.get("shopping.viewport"))
            } else if key.starts_with("cabinet.") || key.starts_with("bookcase.") {
                app.widget_rects.get("details.viewport")
            } else {
                None
            }
            .copied();
            let Some(view) = viewport else { break };
            if view.contains(target.center()) {
                break;
            }
            self.frame(
                app,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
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
            self.settle(app);
        }
        let rect = app.widget_rects[key];
        assert!(
            Rect::from_min_size(Pos2::ZERO, self.size).contains(rect.center()),
            "{key} outside screen"
        );
        for pressed in [true, false] {
            self.frame(
                app,
                vec![
                    Event::PointerMoved(rect.center()),
                    Event::PointerButton {
                        pos: rect.center(),
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        self.settle(app);
    }
    fn type_active(&self, app: &mut DesignerApp, key: &str, text: &str) {
        self.click(app, key);
        assert!(
            self.ctx.wants_keyboard_input(),
            "{key} must actually have focus"
        );
        self.frame(
            app,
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
                Event::Text(text.into()),
            ],
        );
        assert!(
            self.ctx.wants_keyboard_input(),
            "typing must leave the editor focused"
        );
    }
    fn save_as(&self, app: &mut DesignerApp, choice: Option<&Path>) -> String {
        app.queue_save_as_choice(choice.map(Path::to_path_buf));
        self.settle(app)
    }
}
fn sizes() -> [Vec2; 2] {
    [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)]
}
fn fixture() -> DesignerApp {
    let mut app = input::fixture();
    // This slice concerns immediate input submission, not timer scheduling.
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    app
}
fn select_width(ui: &Ui, app: &mut DesignerApp) {
    ui.click(app, "drawing.base");
    ui.click(app, "cabinet.inspect");
}
fn width(app: &DesignerApp) -> Length {
    app.session.project().cabinet("base").unwrap().2.width
}
fn assert_owned(path: &Path) {
    let mut other = Session::new(sawdraft::defaults::empty_project());
    assert!(
        other.open(path).is_err(),
        "active file must remain exclusively owned"
    );
}

#[test]
fn save_as_submits_exact_measurement_and_ignores_format_only_edits() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let copy = dir.file("copy.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        let ui = Ui::new(size);
        select_width(&ui, &mut app);
        let original = app.session.project().clone();
        // Both unchanged and reformatted input must remain exact no-ops,
        // including revision and Undo history, even when explicitly submitted.
        for text in ["36", "36.000"] {
            ui.type_active(&mut app, "cabinet.width", text);
            ui.save_as(&mut app, Some(&source));
            assert_eq!(
                app.session.project(),
                &original,
                "formatting is not a design edit"
            );
            assert!(!app.session.can_undo());
        }
        let source_bytes = std::fs::read(&source).unwrap();
        ui.type_active(&mut app, "cabinet.width", "33 1/2");
        assert_eq!(
            app.session.project(),
            &original,
            "typing is buffered until submission"
        );
        ui.save_as(&mut app, Some(&copy));
        let saved = persistence::load_project(&copy).unwrap();
        assert_eq!(
            saved.cabinet("base").unwrap().2.width,
            Length::inch(67, 2),
            "Save As must submit the active measurement before copying"
        );
        assert_eq!(
            app.session.project(),
            &saved,
            "no stale frame may overwrite submitted input"
        );
        assert_eq!(app.session.path.as_ref(), Some(&copy));
        assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
        assert_owned(&copy);
        assert!(app.session.undo());
        assert_eq!(width(&app), Length::whole(36));
        assert!(
            !app.session.can_undo(),
            "one submitted edit creates one undo step"
        );
        assert!(app.session.redo());
        assert_eq!(width(&app), Length::inch(67, 2));
    }
}

#[test]
fn save_as_submits_supported_shopping_prices() {
    // Each existing buffered price target must use its own current commit path.
    for size in sizes() {
        for kind in ["stock", "hardware", "hardwood"] {
            let dir = files::Scratch::new();
            let copy = dir.file("priced.json");
            let mut app = fixture();
            let ui = Ui::new(size);
            ui.click(&mut app, "destination.Shopping");
            ui.click(&mut app, "project.catalog");
            let prefix = format!("shopping.price.{kind}.");
            let key = app
                .widget_rects
                .keys()
                .find(|k| k.starts_with(&prefix))
                .unwrap_or_else(|| {
                    panic!(
                        "fixture must expose {kind} prices: {:?}",
                        app.widget_rects.keys()
                    )
                })
                .clone();
            let id = key.strip_prefix(&prefix).unwrap();
            let original = app.session.project().clone();
            ui.type_active(&mut app, &key, "12.34");
            assert_eq!(app.session.project(), &original);
            ui.save_as(&mut app, Some(&copy));
            let saved = persistence::load_project(&copy).unwrap();
            let price = match kind {
                "stock" => {
                    saved
                        .stocks
                        .iter()
                        .find(|s| s.id == id)
                        .unwrap()
                        .price_cents
                }
                "hardware" => {
                    saved
                        .hardware
                        .iter()
                        .find(|h| h.id == id)
                        .unwrap()
                        .price_cents
                }
                "hardwood" => saved
                    .hardwood_purchasing
                    .get(id)
                    .and_then(|h| h.price_per_board_foot_cents),
                _ => unreachable!(),
            };
            assert_eq!(
                price,
                Some(1234),
                "Save As must submit the active shopping price: {kind}"
            );
            assert_eq!(app.session.project(), &saved);
            assert!(app.session.undo());
            assert!(app.session.redo());
            let accepted = app.session.project().clone();
            for invalid in ["-1", "NaN", "1/"] {
                ui.type_active(&mut app, &key, invalid);
                let rejected = dir.file("invalid-price.json");
                let shown = ui.save_as(&mut app, Some(&rejected));
                assert!(
                    !rejected.exists(),
                    "invalid {kind} price must block Save As"
                );
                assert_eq!(app.session.project(), &accepted);
                assert_eq!(app.session.path.as_ref(), Some(&copy));
                assert!(
                    shown.contains("nonnegative price"),
                    "retain the existing price validator feedback: {shown}"
                );
            }
            // Repair using numerically identical text: clearing an error must
            // not itself create another design revision or Undo operation.
            ui.type_active(&mut app, &key, "12.340");
            ui.save_as(&mut app, Some(&copy));
            assert_eq!(app.session.project(), &accepted);
            assert!(!ui.settle(&mut app).contains("nonnegative price"));
        }
    }
}

#[test]
fn save_as_submits_bookcase_source_without_changing_verification() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let copy = dir.file("bookcase.json");
        let mut app = fixture();
        let (project, id) = sawdraft::bookcase::add(
            app.session.project(),
            "run",
            0,
            Length::whole(60),
            Length::whole(30),
            None,
        )
        .unwrap();
        app = DesignerApp::new(project, None);
        app.set_autosave_clock(Box::new(|| Duration::ZERO));
        let ui = Ui::new(size);
        ui.click(&mut app, &format!("drawing.{id}"));
        ui.click(&mut app, "bookcase.verification");
        let original = app.session.project().clone();
        ui.type_active(&mut app, "bookcase.source", "My measured shop drawing");
        assert_eq!(app.session.project(), &original);
        ui.save_as(&mut app, Some(&copy));
        let saved = persistence::load_project(&copy).unwrap();
        let group = sawdraft::bookcase::group(&saved, &id).unwrap().2;
        assert_eq!(
            group.source, "My measured shop drawing",
            "Save As must submit the active bookcase source"
        );
        assert!(!group.construction_verified);
        assert_eq!(app.session.project(), &saved);
        assert!(app.session.undo());
        assert_eq!(
            sawdraft::bookcase::group(app.session.project(), &id)
                .unwrap()
                .2
                .source,
            sawdraft::bookcase::group(&original, &id).unwrap().2.source
        );
    }
}

#[test]
fn save_as_blocks_incomplete_input_and_allows_correction() {
    for size in sizes() {
        for text in ["1/", "1/0"] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("must-not-exist.json");
            let mut app = fixture();
            app.session.save_as(&source).unwrap();
            let before = app.session.project().clone();
            let bytes = std::fs::read(&source).unwrap();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", text);
            let shown = ui.save_as(&mut app, Some(&copy));
            assert!(
                !copy.exists(),
                "Save As must not create a destination for invalid active input"
            );
            assert_eq!(app.session.project(), &before);
            assert_eq!(app.session.path.as_ref(), Some(&source));
            assert_eq!(std::fs::read(&source).unwrap(), bytes);
            assert!(!app.session.can_undo());
            assert_owned(&source);
            let error = app
                .widget_rects
                .get("error.cabinet.width")
                .expect("correction feedback must remain at the field");
            assert!(Rect::from_min_size(Pos2::ZERO, size).intersects(*error));
            assert!(
                shown.contains(text),
                "feedback must identify the rejected input: {shown}"
            );
            // Idle frames must not dismiss the failure or perform a delayed copy.
            ui.settle(&mut app);
            assert!(!copy.exists());
            ui.type_active(&mut app, "cabinet.width", "33 1/2");
            ui.save_as(&mut app, Some(&copy));
            assert_eq!(
                persistence::load_project(&copy)
                    .unwrap()
                    .cabinet("base")
                    .unwrap()
                    .2
                    .width,
                Length::inch(67, 2)
            );
        }
    }
}

#[test]
fn cancelled_save_as_keeps_submitted_edits_and_source_ownership() {
    for size in sizes() {
        let dir = files::Scratch::new();
        let source = dir.file("source.json");
        let mut app = fixture();
        app.session.save_as(&source).unwrap();
        files::rename(&mut app.session, "Already accepted work");
        let identity = app.session.instance_id();
        let ui = Ui::new(size);
        select_width(&ui, &mut app);
        ui.type_active(&mut app, "cabinet.width", "33 1/2");
        ui.save_as(&mut app, None);
        assert_eq!(
            width(&app),
            Length::inch(67, 2),
            "cancelled destination choice must retain the submitted valid edit"
        );
        assert_eq!(app.session.project().name, "Already accepted work");
        assert_eq!(app.session.instance_id(), identity);
        assert_eq!(app.session.path.as_ref(), Some(&source));
        assert_eq!(app.cabinet_id.as_deref(), Some("base"));
        assert!(app.widget_rects.contains_key("cabinet.width"));
        assert_owned(&source);
        assert!(app.session.undo());
        assert_eq!(width(&app), Length::whole(36));
        assert_eq!(app.session.project().name, "Already accepted work");
        assert!(app.session.redo());
        let copy = dir.file("later.json");
        ui.save_as(&mut app, Some(&copy));
        assert_eq!(
            persistence::load_project(&copy).unwrap(),
            *app.session.project()
        );
    }
}

#[test]
fn save_as_requires_explicit_review_of_changes_to_cut_parts() {
    for size in sizes() {
        for apply in [false, true] {
            let dir = files::Scratch::new();
            let source = dir.file("source.json");
            let copy = dir.file("reviewed.json");
            let mut app = fixture();
            // Select an actually affected, ready physical part via the existing
            // preview seam; do not invent a progress record or force a dialog.
            let mut candidate = app.session.project().clone();
            candidate.rooms[0].runs[0].cabinets[0].width = Length::inch(67, 2);
            let part = app
                .session
                .design()
                .parts
                .iter()
                .find(|p| {
                    p.ready
                        && app
                            .session
                            .preview_project(candidate.clone())
                            .design()
                            .parts
                            .iter()
                            .find(|next| next.id == p.id)
                            .is_some_and(|next| next.width != p.width || next.length != p.length)
                })
                .expect("fixture needs a ready part affected by width")
                .id
                .clone();
            app.session.mark_progress(&part, BuildState::Cut).unwrap();
            assert!(!app.session.preview_project(candidate).impacts().is_empty());
            app.session.save_as(&source).unwrap();
            let before = app.session.project().clone();
            let bytes = std::fs::read(&source).unwrap();
            let ui = Ui::new(size);
            select_width(&ui, &mut app);
            ui.type_active(&mut app, "cabinet.width", "33 1/2");
            let shown = ui.save_as(&mut app, Some(&copy));
            assert!(
                !copy.exists(),
                "Save As must wait for explicit proposal review before copying"
            );
            assert_eq!(app.session.project(), &before);
            assert_eq!(app.session.path.as_ref(), Some(&source));
            assert_eq!(std::fs::read(&source).unwrap(), bytes);
            assert!(shown.contains("Review proposed change"));
            assert!(app.widget_rects.contains_key("preview.apply"));
            ui.settle(&mut app);
            assert!(!copy.exists());
            ui.click(
                &mut app,
                if apply {
                    "preview.apply"
                } else {
                    "preview.cancel"
                },
            );
            if apply {
                assert_eq!(width(&app), Length::inch(67, 2));
                // A fresh explicit request works whether review resumed the
                // first request or left the user in the editor.
                if !copy.exists() {
                    ui.save_as(&mut app, Some(&copy));
                }
                let saved = persistence::load_project(&copy).unwrap();
                assert_eq!(saved.cabinet("base").unwrap().2.width, Length::inch(67, 2));
                assert!(!saved.build_history.is_empty());
            } else {
                ui.settle(&mut app);
                assert_eq!(app.session.project(), &before);
                assert!(!copy.exists(), "cancelling review must cancel the copy");
                assert_owned(&source);
            }
        }
    }
}
