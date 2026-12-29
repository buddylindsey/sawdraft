//! Real DesktopApp input; no simulated transition or persistence implementation.
#![allow(dead_code)]
#[path = "pending_transitions.rs"]
pub(crate) mod pending;
#[path = "welcome_creation.rs"]
pub(crate) mod welcome;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use sawdraft::{
    application::Session, measure::Length, model::Project, persistence, ui::DesktopApp,
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub use welcome::{Scratch, isolated, size};

pub fn frame(ctx: &egui::Context, app: &mut DesktopApp, events: Vec<Event>) -> String {
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size())),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    for viewport in out.viewport_output.values() {
        assert!(
            !viewport
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close)),
            "Close project must keep the application window open"
        );
    }
    fn collect(shape: &egui::Shape, text: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                text.push_str(t.galley.text());
                text.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for s in out.shapes {
        collect(&s.shape, &mut text);
    }
    assert!(
        !app.widget_rects.contains_key("unsaved.cancel"),
        "ordinary Close must use the shared automatic gate, not Save/Discard"
    );
    text
}
pub fn settle(ctx: &egui::Context, app: &mut DesktopApp) -> String {
    let mut text = String::new();
    for _ in 0..4 {
        text = frame(ctx, app, vec![]);
    }
    text
}
pub fn click(ctx: &egui::Context, app: &mut DesktopApp, key: &str) {
    settle(ctx, app);
    // Inspector controls may need the same real scrolling used by other input tests.
    for _ in 0..30 {
        let target = *app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("missing usable {key}"));
        let view = app.widget_rects.get("details.viewport").copied();
        if !key.starts_with("cabinet.") || view.is_none_or(|v| v.contains(target.center())) {
            break;
        }
        let view = view.unwrap();
        frame(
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
        settle(ctx, app);
    }
    let r = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("missing usable {key}"));
    assert!(
        Rect::from_min_size(Pos2::ZERO, size()).contains_rect(r),
        "{key} clipped at {:?}",
        size()
    );
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(r.center()),
                Event::PointerButton {
                    pos: r.center(),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    settle(ctx, app);
}
pub fn enter(ctx: &egui::Context, app: &mut DesktopApp) {
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}
pub fn type_width(ctx: &egui::Context, app: &mut DesktopApp, value: &str) {
    click(ctx, app, "drawing.base");
    if !app.widget_rects.contains_key("cabinet.width") {
        click(ctx, app, "cabinet.inspect");
    }
    click(ctx, app, "cabinet.width");
    assert!(ctx.wants_keyboard_input());
    frame(
        ctx,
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
            Event::Text(value.into()),
        ],
    );
    assert!(
        ctx.wants_keyboard_input(),
        "leave the width actively edited without Enter"
    );
}
pub fn close(ctx: &egui::Context, app: &mut DesktopApp) {
    click(ctx, app, "file.menu");
    assert!(
        settle(ctx, app).contains("Close project"),
        "Project menu must expose working Close project"
    );
    // New receipt follows existing open/new/save_as action names.
    click(ctx, app, "close");
}
pub fn until(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    why: &str,
    pred: impl Fn(&DesktopApp, &str) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let text = frame(ctx, app, vec![]);
        if pred(app, &text) {
            return;
        }
        assert!(Instant::now() < deadline, "{why}: {text}");
        std::thread::yield_now();
    }
}
pub fn history() -> PathBuf {
    persistence::unsaved_project_path().with_file_name("recent-projects.json")
}
pub fn paths() -> Vec<PathBuf> {
    sawdraft::ui::RecentProjects::load(history())
        .unwrap()
        .entries()
        .iter()
        .map(|e| e.path.clone())
        .collect()
}
pub fn fixture(path: &Path) -> Project {
    let mut editor = pending::fixture();
    editor.session.save_as(path).unwrap();
    editor.session.project().clone()
}
pub fn open(ctx: &egui::Context, path: &Path) -> DesktopApp {
    let mut app = DesktopApp::new();
    let path = path.to_owned();
    app.set_open_picker(Box::new(move || Some(path.clone())));
    click(ctx, &mut app, "welcome.open");
    assert!(app.editor().is_some());
    app
}
pub fn saved_width(path: &Path, inches: i64) {
    assert_eq!(
        persistence::load_project(path)
            .unwrap()
            .cabinet("base")
            .unwrap()
            .2
            .width,
        Length::whole(inches)
    );
}
pub fn owned(path: &Path) {
    assert!(
        Session::open_owned(path).is_err(),
        "editor must retain ownership"
    );
}
pub fn welcome(ctx: &egui::Context, app: &mut DesktopApp, path: &Path) {
    until(
        ctx,
        app,
        "successful Close must return to Welcome",
        |a, text| a.editor().is_none() && text.contains("Welcome"),
    );
    assert!(app.widget_rects.contains_key("welcome.open"));
    assert!(app.widget_rects.contains_key("welcome.new"));
    assert!(!app.widget_rects.contains_key("drawing.base"));
    assert!(
        Session::open_owned(path).is_ok(),
        "Close must release former file lock"
    );
    assert!(
        !persistence::unsaved_project_path().exists(),
        "Close must not create an empty replacement/unsaved document"
    );
}

/// Project primaries only; normal atomic-save .bakN files are deliberately allowed.
pub fn primary_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(primary_files(&path));
        } else if path
            .extension()
            .is_some_and(|ext| ext == "json" || ext == "cabinet")
        {
            files.push(path);
        }
    }
    files.sort();
    files
}
