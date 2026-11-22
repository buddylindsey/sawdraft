#![cfg(feature = "gui")]
#[test]
fn reviewing_recovery_preserves_physical_progress_and_the_deliberate_save() {
    use cabinet_designer::{
        application::part_fingerprint,
        model::{BuildState, Cabinet, ProgressRecord, Run, RunKind},
        persistence,
    };
    let root = std::env::temp_dir().join(format!("cabinet-ui-recovery-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("house.cabinet.json");
    let mut saved = defaults::empty_project();
    let mut run = Run::new("Bench run", RunKind::Wall);
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Drawer bench"));
    saved.rooms[0].runs.push(run);
    persistence::save_project(&saved, &path).unwrap();
    let mut recovered = saved.clone();
    recovered.revision = saved.revision + 1;
    recovered.name = "Recovered workshop changes".into();
    let part = cabinet_designer::engine::calculate(&recovered)
        .parts
        .into_iter()
        .find(|p| p.ready)
        .expect("Reference base has ready physical parts");
    recovered.progress.insert(
        part.id.clone(),
        ProgressRecord {
            state: BuildState::Cut,
            fingerprint: part_fingerprint(&part),
            original: Some(part.clone()),
        },
    );
    persistence::save_recovery(&recovered, &path).unwrap();
    let ctx = egui::Context::default();
    let mut app = DesignerApp::new(saved.clone(), Some(path.clone()));
    frame(&ctx, &mut app, vec![]);
    assert!(app.widget_rects.contains_key("recovery.restore"));
    click(&ctx, &mut app, "recovery.restore");
    assert_eq!(
        app.session.project, saved,
        "Review leaves deliberate session untouched"
    );
    click(&ctx, &mut app, "preview.apply");
    assert_eq!(app.session.project.name, recovered.name);
    assert_eq!(app.session.project.revision, recovered.revision);
    assert_eq!(
        app.session.project.progress[&part.id].state,
        BuildState::Cut
    );
    assert_eq!(app.session.project.progress[&part.id].original, Some(part));
    assert!(
        app.session.dirty,
        "Restored recovery requires an explicit deliberate Save"
    );
    assert_eq!(
        persistence::load_project(&path).unwrap(),
        saved,
        "Recovery must not overwrite the deliberate project file"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn plan_drag_snaps_and_zoom_does_not_change_source_dimensions() {
    let ctx = egui::Context::default();
    let mut project = defaults::empty_project();
    project.rooms.clear();
    let mut app = DesignerApp::new(project, None);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    click(&ctx, &mut app, "preset.three");
    let id = app.cabinet_id.clone().unwrap();
    let original = app.session.project.cabinet(&id).unwrap().2.clone();
    click(&ctx, &mut app, "workspace.Plan");
    let rect = app.widget_rects[&format!("drawing.{id}")];
    let start = rect.center();
    let scale = rect.width() / original.width.inches() as f32;
    let end = start + Vec2::new(scale * 7.25, 0.);
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(&ctx, &mut app, vec![]);
    let changed = app.session.project.cabinet(&id).unwrap().2;
    assert_eq!(
        changed.offset,
        original.offset + "7 1/4".parse::<Length>().unwrap(),
        "Visual placement must commit the snapped run offset"
    );
    assert_eq!(
        changed.width, original.width,
        "Moving does not resize the box"
    );
    let before = app.widget_rects[&format!("drawing.{id}")].width();
    let canvas = app.widget_rects["drawing.canvas"].center();
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(canvas),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., 100.),
                modifiers: Modifiers::NONE,
            },
        ],
    );
    for _ in 0..5 {
        frame(&ctx, &mut app, vec![]);
    }
    assert!(
        app.widget_rects[&format!("drawing.{id}")].width() > before,
        "Scroll visibly zooms drawing geometry"
    );
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.width,
        original.width,
        "Inspection zoom never changes source dimensions"
    );
    click(&ctx, &mut app, "workspace.Purchases");
    assert!(
        app.widget_rects.contains_key("project.catalog"),
        "Purchase review provides a route to enter prices"
    );
    click(&ctx, &mut app, "workspace.Cutting");
    assert!(
        app.widget_rects.keys().any(|k| k.starts_with("cutting.")),
        "Ready ordinary drawer parts receive selectable stock placements"
    );
}
#[test]
fn generated_cabinet_import_is_validated_previewed_and_cancellable() {
    let ctx = egui::Context::default();
    let mut project = defaults::empty_project();
    project.rooms.clear();
    let mut app = DesignerApp::new(project, None);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    click(&ctx, &mut app, "preset.three");
    let id = app.cabinet_id.clone().unwrap();
    let json = serde_json::to_string_pretty(
        &cabinet_designer::persistence::cabinet_document(&app.session.project, &id).unwrap(),
    )
    .unwrap();
    let before = app.session.project.clone();
    click(&ctx, &mut app, "import");
    click(&ctx, &mut app, "import.text");
    frame(&ctx, &mut app, vec![Event::Text(json.clone())]);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "import.preview");
    assert!(app.widget_rects.contains_key("preview.apply"));
    assert_eq!(
        app.session.project, before,
        "Import preview does not mutate the source project"
    );
    click(&ctx, &mut app, "preview.cancel");
    assert_eq!(app.session.project, before);
    click(&ctx, &mut app, "import");
    click(&ctx, &mut app, "import.preview");
    click(&ctx, &mut app, "preview.apply");
    let cabinets = &app.session.project.rooms[0].runs[0].cabinets;
    assert_eq!(cabinets.len(), 2);
    assert_ne!(
        cabinets[0].id, cabinets[1].id,
        "Reusable import must renew physical identities"
    );
}

use cabinet_designer::{
    defaults,
    measure::Length,
    model::CabinetKind,
    ui::{DesignerApp, Workspace},
};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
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
fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    // Let newly opened/closed windows finish positioning before locating a real pointer target.
    for _ in 0..4 { frame(ctx, app, vec![]); }
    let p = app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| {
            panic!(
                "Missing visible control {key}; available: {:?}",
                app.widget_rects.keys().collect::<Vec<_>>()
            )
        })
        .center();
    frame(
        ctx,
        app,
        vec![
            Event::PointerMoved(p),
            Event::PointerButton {
                pos: p,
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
            pos: p,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(ctx, app, vec![]);
}
fn edit(ctx: &egui::Context, app: &mut DesignerApp, key: &str, text: &str) {
    click(ctx, app, key);
    let command = Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };
    frame(
        ctx,
        app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: command,
            },
            Event::Text(text.into()),
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(ctx, app, vec![]);
}
#[test]
fn beginner_creates_and_edits_cabinet_through_real_egui_input() {
    let ctx = egui::Context::default();
    let mut project = defaults::empty_project();
    project.rooms.clear();
    let mut app = DesignerApp::new(project, None);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    assert_eq!(app.session.project.rooms.len(), 1);
    edit(&ctx, &mut app, "room.ceiling", "108");
    click(&ctx, &mut app, "add_run");
    assert_eq!(app.session.project.rooms[0].runs.len(), 1);
    click(&ctx, &mut app, "preset.three");
    assert_eq!(app.session.project.rooms[0].runs[0].cabinets.len(), 1);
    assert_eq!(app.workspace, Workspace::Cabinet);
    let id = app.cabinet_id.clone().unwrap();
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.sections[0]
            .fronts
            .len(),
        3
    );
    assert!(app.widget_rects.contains_key("view.Exploded"));
    edit(&ctx, &mut app, "cabinet.width", "42 1/2");
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.width,
        "42 1/2".parse::<Length>().unwrap()
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.width,
        Length::whole(36)
    );
    click(&ctx, &mut app, "redo");
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.width,
        "42 1/2".parse::<Length>().unwrap()
    );
    for name in [
        "Front", "Back", "Left", "Right", "Top", "Bottom", "Section", "Exploded",
    ] {
        click(&ctx, &mut app, &format!("view.{name}"));
        assert_eq!(app.workspace, Workspace::Cabinet);
        assert!(app.widget_rects.keys().any(|k| k.starts_with("drawing.")));
    }
    // Choose the last painted physical part: an earlier part can be hidden behind a later panel.
    let key = app
        .session
        .design
        .parts
        .iter()
        .rev()
        .map(|part| format!("drawing.{}", part.id))
        .find(|key| app.widget_rects.contains_key(key))
        .expect("Exploded drawing has a visible selectable physical part");
    click(&ctx, &mut app, &key);
    assert!(
        app.session
            .design
            .parts
            .iter()
            .any(|p| p.id == app.selected),
        "An overlapping exploded view must select the visible physical part under the pointer"
    );
    assert!(app.widget_rects.contains_key("part.edit_cabinet"));
    click(&ctx, &mut app, "part.edit_cabinet");
    assert_eq!(app.selected, id);
    click(&ctx, &mut app, "preset.sink");
    assert_eq!(
        app.session
            .project
            .cabinet(app.cabinet_id.as_ref().unwrap())
            .unwrap()
            .2
            .kind,
        CabinetKind::Sink
    );
    assert!(
        !app.session.design.issues.is_empty(),
        "Missing sink data must remain visible"
    );
    let run = &app.session.project.rooms[0].runs[0];
    let drawers = run.cabinets.iter().find(|c| c.id == id).unwrap();
    let sink = run.cabinets.last().unwrap();
    assert!(
        sink.offset >= drawers.offset + drawers.width,
        "Mixed base/sink presets must occupy sequential floor positions"
    );
}
#[test]
fn fitting_is_previewed_and_cancel_does_not_change_the_design() {
    let ctx = egui::Context::default();
    let mut project = defaults::empty_project();
    project.rooms.clear();
    let mut app = DesignerApp::new(project, None);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    click(&ctx, &mut app, "preset.three");
    let run_id = app.run_id.clone();
    click(&ctx, &mut app, &format!("tree.{run_id}"));
    let before = app.session.project.clone();
    click(&ctx, &mut app, "run.fit");
    assert!(
        app.widget_rects.contains_key("preview.apply"),
        "Run fitting must show a concrete preview"
    );
    assert_eq!(app.session.project, before);
    click(&ctx, &mut app, "preview.cancel");
    assert_eq!(app.session.project, before);
}
