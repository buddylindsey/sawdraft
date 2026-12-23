//! Actual-input helpers preserve the viewport under test.
#[path = "bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod harness;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
pub use harness::{fixture, frame};
use sawdraft::ui::DesignerApp;
pub const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
pub fn settle(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) -> String {
    let mut text = String::new();
    for _ in 0..4 {
        text = frame(ctx, app, vec![], size);
    }
    text
}
pub fn click(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, key: &str) -> String {
    settle(ctx, app, size);
    let rect = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("missing {key}"));
    assert!(
        Rect::from_min_size(Pos2::ZERO, size).contains_rect(rect),
        "{key} clipped at {size:?}: {rect:?}"
    );
    let mut activated = false;
    for pressed in [true, false] {
        frame(
            ctx,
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
            size,
        );
        activated |= app.activated_controls.contains(key);
    }
    // Replacing a document constructs a fresh DesignerApp and clears receipts.
    // Those actions are verified by their resulting project/path in the tests.
    if !matches!(key, "file.menu" | "unsaved.discard" | "open") && !key.starts_with("file.recent.")
    {
        assert!(activated, "pointer did not activate {key}");
    }
    settle(ctx, app, size)
}
pub fn key(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }],
            size,
        );
    }
    settle(ctx, app, size);
}
pub fn command(shift: bool) -> Modifiers {
    Modifiers {
        command: true,
        ctrl: true,
        shift,
        ..Modifiers::NONE
    }
}
pub fn edit(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, control: &str, value: &str) {
    click(ctx, app, size, control);
    key(ctx, app, size, Key::A, command(false));
    frame(ctx, app, vec![Event::Text(value.into())], size);
    key(ctx, app, size, Key::Enter, Modifiers::NONE);
}
pub fn single_menu(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) {
    let text = settle(ctx, app, size);
    assert_eq!(
        text.lines().filter(|line| line.trim() == "Project").count(),
        1,
        "one Project menu required: {text}"
    );
    assert!(
        !text.lines().any(|line| line.trim() == "Save"),
        "standalone routine Save must be removed"
    );
    assert!(
        !app.widget_rects.contains_key("save"),
        "standalone routine Save must be removed"
    );
    assert!(
        !app.widget_rects.contains_key("save.menu"),
        "duplicate file menu must be removed"
    );
    for control in ["new", "open", "save_as", "settings.project"] {
        assert!(
            !app.widget_rects.contains_key(control),
            "{control} must be grouped inside Project"
        );
    }
    let text = click(ctx, app, size, "file.menu");
    for label in ["new project", "open", "save as", "project settings"] {
        assert!(
            text.to_lowercase().contains(label),
            "missing recognizable action {label}: {text}"
        );
    }
    for control in ["new", "open", "save_as", "settings.project"] {
        let rect = app
            .widget_rects
            .get(control)
            .unwrap_or_else(|| panic!("missing Project action {control}"));
        assert!(
            Rect::from_min_size(Pos2::ZERO, size).contains_rect(*rect),
            "{control} clipped at {size:?}"
        );
    }
    assert!(
        text.contains("Recent projects"),
        "recent history must remain in Project"
    );
    assert!(
        !text
            .lines()
            .any(|line| line.trim().starts_with("Close project")),
        "standalone editors must not offer Close without a Welcome-capable host"
    );
    assert!(
        !app.widget_rects.contains_key("close"),
        "standalone editors must not expose an inert Close control"
    );
    key(ctx, app, size, Key::Escape, Modifiers::NONE);
}
