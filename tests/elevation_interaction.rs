#![cfg(feature = "gui")]

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    defaults,
    measure::Length,
    model::{Cabinet, CabinetKind, Run, RunKind},
    ui::{DesignerApp, Workspace},
};

fn app_with_lower_and_upper() -> (DesignerApp, String, String) {
    let mut project = defaults::legacy_project();
    let mut run = Run::new("Kitchen", RunKind::Wall);
    let mut lower = Cabinet::preset(CabinetKind::Base, "Lower");
    lower.offset = "0".parse::<Length>().unwrap();
    let lower_id = lower.id.clone();
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper");
    upper.offset = "36".parse::<Length>().unwrap();
    upper.mount_height = "54".parse::<Length>().unwrap();
    let upper_id = upper.id.clone();
    run.cabinets.extend([lower, upper]);
    project.rooms[0].runs.push(run);
    let mut app = isolated_app(project);
    app.workspace = Workspace::Elevation;
    (app, lower_id, upper_id)
}

fn isolated_app(project: sawdraft::model::Project) -> DesignerApp {
    let path =
        std::env::temp_dir().join(format!("cabinet-elevation-{}.json", uuid::Uuid::new_v4()));
    let mut app = DesignerApp::new(project, Some(path));
    app.session.path = None;
    app
}

fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1650., 1100.))),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
}

fn click_at(ctx: &egui::Context, app: &mut DesignerApp, pos: Pos2) {
    frame(
        ctx,
        app,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(
        ctx,
        app,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(ctx, app, vec![]);
}

fn click_drawing(ctx: &egui::Context, app: &mut DesignerApp, id: &str) {
    for _ in 0..3 {
        frame(ctx, app, vec![]);
    }
    let rect = app.widget_rects[&format!("drawing.{id}")];
    click_at(ctx, app, rect.center());
}

fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    for _ in 0..3 {
        frame(ctx, app, vec![]);
    }
    let rect = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing control {key}"));
    click_at(ctx, app, rect.center());
}

#[test]
fn cabinet_selection_is_stable_and_drawer_details_require_the_explicit_editor() {
    let ctx = egui::Context::default();
    let (mut app, lower_id, upper_id) = app_with_lower_and_upper();
    frame(&ctx, &mut app, vec![]);
    let lower_front = app.session.project().cabinet(&lower_id).unwrap().2.sections[0].fronts[0]
        .id
        .clone();
    click_drawing(&ctx, &mut app, &lower_id);
    assert_eq!(app.selected, lower_id);
    assert_eq!(app.cabinet_id.as_deref(), Some(lower_id.as_str()));
    assert_eq!(app.workspace, Workspace::Elevation);
    assert!(
        app.widget_rects.contains_key("cabinet.name"),
        "Whole-cabinet selection opens Details"
    );
    assert!(app.widget_rects.contains_key("cabinet.drawer_sizes"));
    click(&ctx, &mut app, "cabinet.drawer_sizes");
    click(&ctx, &mut app, &format!("cabinet.drawer.{lower_front}"));
    assert_eq!(app.selected, lower_front);
    assert_eq!(app.cabinet_id.as_deref(), Some(lower_id.as_str()));
    assert_eq!(app.workspace, Workspace::Elevation);
    assert!(
        app.widget_rects.contains_key("drawer.front_height"),
        "Explicit drawer details follow the selected drawer"
    );

    click_drawing(&ctx, &mut app, &upper_id);
    assert_eq!(
        app.selected, upper_id,
        "A different cabinet is selected as a whole first"
    );
    assert_eq!(app.cabinet_id.as_deref(), Some(upper_id.as_str()));
    assert_eq!(app.workspace, Workspace::Elevation);
    assert!(app.widget_rects.contains_key("cabinet.name"));
}

#[test]
fn active_component_selection_keeps_viewport_and_source_placement() {
    let ctx = egui::Context::default();
    let (mut app, lower_id, _) = app_with_lower_and_upper();
    let before = app.session.project().cabinet(&lower_id).unwrap().2.clone();
    frame(&ctx, &mut app, vec![]);
    let front_id = before.sections[0].fronts[0].id.clone();
    let canvas = app.widget_rects["drawing.canvas"].center();
    let initial = app.widget_rects[&format!("drawing.{lower_id}")];
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(canvas),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., 120.),
                modifiers: Modifiers::NONE,
            },
        ],
    );
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    assert!(app.widget_rects[&format!("drawing.{lower_id}")].width() > initial.width());
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(canvas),
            Event::PointerButton {
                pos: canvas,
                button: PointerButton::Middle,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerMoved(canvas + Vec2::new(18., 8.))],
    );
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: canvas + Vec2::new(18., 8.),
            button: PointerButton::Middle,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(&ctx, &mut app, vec![]);
    // Let the wheel's normal smooth-scroll tail finish before checking selection.
    for _ in 0..60 {
        frame(&ctx, &mut app, vec![]);
    }
    let moved = app.widget_rects[&format!("drawing.{lower_id}")];
    click_drawing(&ctx, &mut app, &lower_id);
    let selected = app.widget_rects[&format!("drawing.{lower_id}")];
    assert!(
        (selected.width() - moved.width()).abs() < 0.1,
        "Opening the compact editor preserves drawing zoom"
    );
    assert!(
        (selected.height() - moved.height()).abs() < 0.1,
        "Opening the compact editor preserves drawing zoom"
    );
    let viewport_before = selected;
    click(&ctx, &mut app, "cabinet.drawer_sizes");
    click(&ctx, &mut app, &format!("cabinet.drawer.{front_id}"));
    let viewport_after = app.widget_rects[&format!("drawing.{lower_id}")];
    let after = app.session.project().cabinet(&lower_id).unwrap().2;
    assert_eq!(after, &before);
    assert!(
        (viewport_after.width() - viewport_before.width()).abs() < 0.1,
        "Drawer selection preserves drawing zoom"
    );
    assert!(
        (viewport_after.height() - viewport_before.height()).abs() < 0.1,
        "Drawer selection preserves drawing zoom"
    );
    assert_eq!(app.workspace, Workspace::Elevation);
    assert_eq!(app.selected, front_id);
}

#[test]
fn sidebar_drawer_rails_can_choose_full_width_and_return_to_height_aware_auto() {
    use sawdraft::{application::Session, model::FrontKind};
    let ctx = egui::Context::default();
    let (mut app, lower_id, _) = app_with_lower_and_upper();
    let mut project = app.session.project().clone();
    let front = &mut project.cabinet_mut(&lower_id).unwrap().sections[0].fronts[0];
    assert_eq!(front.kind, FrontKind::Drawer);
    front.height = Some(Length::whole(6));
    let front_id = front.id.clone();
    app.session = Session::new(project);
    click_drawing(&ctx, &mut app, &lower_id);
    click(&ctx, &mut app, "cabinet.drawer_sizes");
    let key = format!("front.{front_id}.rail_width");
    let accepted = app.session.project().clone();
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    assert_eq!(
        app.session.project(),
        &accepted,
        "Viewing the control does not edit the design"
    );
    click(&ctx, &mut app, &key);
    click(&ctx, &mut app, &format!("{key}.full"));
    assert_eq!(
        app.session.project().cabinet(&lower_id).unwrap().2.sections[0].fronts[0].drawer_rail_width,
        Some("2 5/8".parse().unwrap())
    );
    let top = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.id.contains(&front_id) && p.id.ends_with("rail-top"))
        .unwrap();
    assert_eq!(top.finished_width, "2 5/8".parse().unwrap());
    click(&ctx, &mut app, &key);
    click(&ctx, &mut app, &format!("{key}.auto"));
    assert_eq!(
        app.session.project().cabinet(&lower_id).unwrap().2.sections[0].fronts[0].drawer_rail_width,
        None
    );
    let top = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.id.contains(&front_id) && p.id.ends_with("rail-top"))
        .unwrap();
    assert_eq!(top.finished_width, "1 1/2".parse().unwrap());
    assert!(app.session.undo());
    assert_eq!(
        app.session.project().cabinet(&lower_id).unwrap().2.sections[0].fronts[0].drawer_rail_width,
        Some("2 5/8".parse().unwrap())
    );
}
