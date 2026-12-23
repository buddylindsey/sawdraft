#![cfg(feature = "gui")]
#[test]
fn stacked_uppers_partition_shelves_and_keep_one_automatic_envelope() {
    use sawdraft::model::{Cabinet, Run, RunKind, Shelf, ShelfKind};
    let mut project = defaults::legacy_project();
    let room_id = project.rooms[0].id.clone();
    let mut run = Run::new("Upper wall", RunKind::Wall);
    let run_id = run.id.clone();
    run.auto_upper_height = true;
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Full-height upper");
    upper.height = "54".parse().unwrap();
    upper.mount_height = "54".parse().unwrap();
    upper.sections[0].fronts[0].height = Some("52".parse().unwrap());
    upper.sections[0].shelves = vec![
        Shelf {
            id: "lower-shelf".into(),
            kind: ShelfKind::Adjustable,
            elevation: "18".parse().unwrap(),
            depth: "10".parse().unwrap(),
        },
        Shelf {
            id: "higher-shelf".into(),
            kind: ShelfKind::Adjustable,
            elevation: "32".parse().unwrap(),
            depth: "10".parse().unwrap(),
        },
    ];
    run.cabinets.push(upper);
    project.rooms[0].runs.push(run);
    let ctx = egui::Context::default();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, &format!("tree.{run_id}"));
    click(&ctx, &mut app, "run.upper_stack");
    let cabinets = &app.session.project().rooms[0].runs[0].cabinets;
    assert_eq!(cabinets.len(), 2);
    let lower = &cabinets[0];
    let top = &cabinets[1];
    assert_eq!(lower.height, "27".parse::<Length>().unwrap());
    assert_eq!(top.height, "27".parse::<Length>().unwrap());
    assert_eq!(top.mount_height, "81".parse::<Length>().unwrap());
    assert_eq!(lower.stack_group, top.stack_group);
    assert!(lower.stack_group.is_some());
    assert_eq!((lower.stack_order, top.stack_order), (0, 1));
    assert_eq!(
        lower.sections[0].shelves[0].elevation,
        "18".parse::<Length>().unwrap()
    );
    assert_eq!(
        top.sections[0].shelves[0].elevation,
        "5".parse::<Length>().unwrap()
    );
    assert!(
        cabinets
            .iter()
            .flat_map(|c| &c.sections)
            .flat_map(|s| &s.fronts)
            .all(|f| f.height.is_none())
    );
    assert_ne!(lower.sections[0].id, top.sections[0].id);
    click(&ctx, &mut app, &format!("tree.{room_id}"));
    edit(&ctx, &mut app, "room.ceiling", "102");
    let cabinets = &app.session.project().rooms[0].runs[0].cabinets;
    assert_eq!(cabinets[0].height, "24".parse::<Length>().unwrap());
    assert_eq!(cabinets[1].height, "24".parse::<Length>().unwrap());
    assert_eq!(cabinets[0].mount_height, "54".parse::<Length>().unwrap());
    assert_eq!(cabinets[1].mount_height, "78".parse::<Length>().unwrap());
    assert_eq!(
        cabinets[0].sections[0].shelves[0].elevation,
        "16".parse::<Length>().unwrap()
    );
    assert_eq!(
        cabinets[1].sections[0].shelves[0].elevation,
        "40/9".parse::<Length>().unwrap()
    );
    click(&ctx, &mut app, &format!("tree.{run_id}"));
    click(&ctx, &mut app, "run.upper_auto");
    assert_eq!(
        app.session.project().rooms[0].runs[0].cabinets[1].mount_height,
        "78".parse::<Length>().unwrap(),
        "Fill keeps the stacked column contiguous instead of putting both boxes at 54"
    );
}
#[test]
fn persisted_hardware_defaults_update_inherited_cabinets_and_keep_overrides() {
    use sawdraft::model::HardwareKind;
    let mut project = defaults::legacy_project();
    let original = project
        .hardware
        .iter()
        .find(|h| h.kind == HardwareKind::Pull)
        .unwrap()
        .clone();
    let mut alternate = original.clone();
    alternate.id = "alternate-pull".into();
    alternate.name = "Alternate pull".into();
    project.hardware.push(alternate.clone());
    project.hardware_defaults.pull_id = Some(original.id.clone());
    let ctx = egui::Context::default();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    add_preset(&ctx, &mut app, "three");
    let inherited_id = app.cabinet_id.clone().unwrap();
    assert_eq!(
        app.session
            .project()
            .cabinet(&inherited_id)
            .unwrap()
            .2
            .pull_id,
        None
    );
    assert!(
        app.session
            .project()
            .cabinet(&inherited_id)
            .unwrap()
            .2
            .slide_id
            .is_empty()
    );
    click(&ctx, &mut app, "cabinet.duplicate");
    let explicit_id = app.cabinet_id.clone().unwrap();
    click(&ctx, &mut app, "cabinet.construction");
    click(&ctx, &mut app, "cabinet.pull");
    click(
        &ctx,
        &mut app,
        &format!("cabinet.pull.option.{}", original.id),
    );
    click(&ctx, &mut app, "project.settings");
    click(&ctx, &mut app, "defaults.pull");
    click(
        &ctx,
        &mut app,
        &format!("defaults.pull.option.{}", alternate.id),
    );
    assert_eq!(
        app.session.project().hardware_defaults.pull_id,
        Some(alternate.id.clone())
    );
    let inherited = app.session.project().cabinet(&inherited_id).unwrap().2;
    let explicit = app.session.project().cabinet(&explicit_id).unwrap().2;
    assert_eq!(
        app.session
            .project()
            .effective_hardware_id(inherited, HardwareKind::Pull),
        Some(alternate.id.as_str())
    );
    assert_eq!(
        app.session
            .project()
            .effective_hardware_id(explicit, HardwareKind::Pull),
        Some(original.id.as_str())
    );
    click(&ctx, &mut app, &format!("tree.{explicit_id}"));
    if !app.widget_rects.contains_key("cabinet.pull") {
        click(&ctx, &mut app, "cabinet.construction");
    }
    click(&ctx, &mut app, "cabinet.pull");
    click(&ctx, &mut app, "cabinet.pull.none");
    let explicit = app.session.project().cabinet(&explicit_id).unwrap().2;
    assert_eq!(explicit.pull_id, Some(String::new()));
    assert_eq!(
        app.session
            .project()
            .effective_hardware_id(explicit, HardwareKind::Pull),
        None,
        "Explicit no-hardware is distinct from inheritance"
    );
}

#[test]
fn explicit_legacy_restore_preserves_exact_physical_progress_and_the_deliberate_save() {
    use sawdraft::{
        application::part_fingerprint,
        model::{BuildState, Cabinet, ProgressRecord, Run, RunKind},
        persistence,
    };
    let root = std::env::temp_dir().join(format!("cabinet-ui-recovery-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("house.cabinet.json");
    let mut saved = defaults::legacy_project();
    let mut run = Run::new("Bench run", RunKind::Wall);
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Drawer bench"));
    saved.rooms[0].runs.push(run);
    persistence::save_project(&saved, &path).unwrap();
    let mut recovered = saved.clone();
    recovered.revision = saved.revision + 1;
    recovered.name = "Recovered workshop changes".into();
    let part = sawdraft::engine::calculate(&recovered)
        .parts
        .into_iter()
        .find(|p| p.ready)
        .expect("Reference base has ready physical parts");
    recovered.progress.insert(
        part.id.clone(),
        ProgressRecord {
            cut_quantity: None,
            assembled_quantity: None,
            state: BuildState::Cut,
            fingerprint: part_fingerprint(&part),
            original: Some(part.clone()),
        },
    );
    persistence::save_recovery(&recovered, &path).unwrap();
    let ctx = egui::Context::default();
    let mut app = DesignerApp::new(saved.clone(), Some(path.clone()));
    frame(&ctx, &mut app, vec![]);
    assert!(!app.widget_rects.contains_key("recovery.restore"));
    assert_eq!(app.session.project(), &saved);
    assert_eq!(
        app.session.discover_recovery().unwrap(),
        Some(recovered.clone())
    );
    app.session.restore_recovery().unwrap();
    assert_eq!(
        app.session.project(),
        &recovered,
        "Restore opens the exact checkpoint in one step"
    );
    assert!(!app.widget_rects.contains_key("preview.apply"));
    assert_eq!(app.session.project().name, recovered.name);
    assert_eq!(app.session.project().revision, recovered.revision);
    assert_eq!(
        app.session.project().progress[&part.id].state,
        BuildState::Cut
    );
    assert_eq!(
        app.session.project().progress[&part.id].original,
        Some(part)
    );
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
fn elevation_drag_snaps_and_zoom_does_not_change_source_dimensions() {
    let ctx = egui::Context::default();
    let mut project = defaults::legacy_project();
    project.rooms.clear();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    add_preset(&ctx, &mut app, "three");
    let id = app.cabinet_id.clone().unwrap();
    let original = app.session.project().cabinet(&id).unwrap().2.clone();
    click(&ctx, &mut app, "destination.Design");
    assert_eq!(app.workspace, Workspace::Elevation);
    assert!(!app.widget_rects.contains_key("workspace.Plan"));
    click(&ctx, &mut app, "drawing.fit");
    for _ in 0..40 {
        frame(&ctx, &mut app, vec![]);
    }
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
    let changed = app.session.project().cabinet(&id).unwrap().2;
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
        app.session.project().cabinet(&id).unwrap().2.width,
        original.width,
        "Inspection zoom never changes source dimensions"
    );
    click(&ctx, &mut app, "destination.Shopping");
    assert!(
        app.widget_rects.contains_key("project.catalog"),
        "Purchase review provides a route to enter prices"
    );
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "workshop.tab.cutting");
    assert!(
        app.widget_rects.keys().any(|k| k.starts_with("cutting.")),
        "Ready ordinary drawer parts receive selectable stock placements"
    );
}
#[test]
fn generated_cabinet_import_is_validated_previewed_and_cancellable() {
    let ctx = egui::Context::default();
    let mut project = defaults::legacy_project();
    project.rooms.clear();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    add_preset(&ctx, &mut app, "three");
    let id = app.cabinet_id.clone().unwrap();
    let json = serde_json::to_string_pretty(
        &sawdraft::persistence::cabinet_document(app.session.project(), &id).unwrap(),
    )
    .unwrap();
    let before = app.session.project().clone();
    click(&ctx, &mut app, "file.menu");
    click(&ctx, &mut app, "import");
    click(&ctx, &mut app, "import.text");
    frame(&ctx, &mut app, vec![Event::Text(json.clone())]);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "import.preview");
    assert!(app.widget_rects.contains_key("preview.apply"));
    assert_eq!(
        *app.session.project(),
        before,
        "Import preview does not mutate the source project"
    );
    click(&ctx, &mut app, "preview.cancel");
    assert_eq!(*app.session.project(), before);
    click(&ctx, &mut app, "file.menu");
    click(&ctx, &mut app, "import");
    click(&ctx, &mut app, "import.preview");
    click(&ctx, &mut app, "preview.apply");
    let cabinets = &app.session.project().rooms[0].runs[0].cabinets;
    assert_eq!(cabinets.len(), 2);
    assert_ne!(
        cabinets[0].id, cabinets[1].id,
        "Reusable import must renew physical identities"
    );
}

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    defaults,
    measure::Length,
    model::CabinetKind,
    ui::{DesignerApp, Workspace},
};
fn isolated_app(project: sawdraft::model::Project) -> DesignerApp {
    // Keep unrelated real desktop recovery files out of deterministic UI fixtures.
    let recovery_base = std::env::temp_dir().join(format!(
        "cabinet-ui-{}.json",
        sawdraft::model::new_id("test")
    ));
    let mut app = DesignerApp::new(project, Some(recovery_base));
    app.session.path = None;
    app
}
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
    raw_frame(ctx, app, events);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while app.report_work_pending() {
        assert!(
            std::time::Instant::now() < deadline,
            "workshop report did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
        raw_frame(ctx, app, vec![]);
    }
    raw_frame(ctx, app, vec![]);
}
fn raw_frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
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
    if key.starts_with("defaults.") && !app.widget_rects.contains_key(key) {
        click(ctx, app, "setup.tab.1");
    }

    if key.starts_with("insert.choice.") && !app.widget_rects.contains_key(key) {
        let category = if matches!(key, "insert.choice.Bookcase" | "insert.choice.Reserved") {
            2
        } else if matches!(
            key,
            "insert.choice.Range"
                | "insert.choice.Dishwasher"
                | "insert.choice.Refrigerator"
                | "insert.choice.Freezer"
                | "insert.choice.IceMachine"
                | "insert.choice.WineCooler"
                | "insert.choice.UndercounterFridge"
                | "insert.choice.UndercounterAppliance"
        ) {
            1
        } else {
            0
        };
        click(ctx, app, &format!("insert.category.{category}"));
    }
    if matches!(
        key,
        "bookcase.add_above" | "appliance.add_cooktop" | "cabinet.stack"
    ) && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "cabinet.add_above");
    }

    if key == "destination.Materials" {
        click(ctx, app, "destination.Shopping");
        return;
    }
    if key == "destination.Workshop" {
        click(ctx, app, "destination.Plans");
        return;
    }
    if key == "units.selector" {
        click(ctx, app, "file.menu");
        click(ctx, app, "settings.project");
        return;
    }
    if let Some(id) = key.strip_prefix("tree.") {
        if app.widget_rects.contains_key("setup.close") {
            click(ctx, app, "setup.close");
        }

        if app.destination != sawdraft::ui::Destination::Design {
            click(ctx, app, "destination.Design");
        }
        if app.session.project().rooms.iter().any(|room| room.id == id) {
            click(ctx, app, "design.room");
            click(ctx, app, &format!("room.{id}"));
            click(ctx, app, "space.menu");
            click(ctx, app, "space.room_details");
            return;
        }
        if app
            .session
            .project()
            .rooms
            .iter()
            .flat_map(|room| &room.runs)
            .any(|run| run.id == id)
        {
            click(ctx, app, "design.run");
            click(ctx, app, &format!("run.{id}"));
            click(ctx, app, "space.menu");
            click(ctx, app, "space.run_details");
            return;
        }
        if let Some((room, run, _)) = app.session.project().cabinet(id) {
            let room_id = room.id.clone();
            let run_id = run.id.clone();
            if app.room_id != room_id {
                click(ctx, app, "design.room");
                click(ctx, app, &format!("room.{room_id}"));
            }
            if app.run_id != run_id {
                click(ctx, app, "design.run");
                click(ctx, app, &format!("run.{run_id}"));
            }
            click(ctx, app, &format!("drawing.{id}"));
            return;
        }
        if app
            .session
            .project()
            .rooms
            .iter()
            .flat_map(|room| &room.runs)
            .any(|run| {
                run.built_ins.iter().any(|built_in| built_in.id == id)
                    || run
                        .appliance_openings
                        .iter()
                        .any(|opening| opening.id == id)
            })
        {
            click(ctx, app, &format!("drawing.{id}"));
            return;
        }
    }
    if key == "add_room" {
        click(ctx, app, "design.room");
        click(ctx, app, "space.add_room");
        return;
    }
    if key == "destination.Progress" {
        if !app.widget_rects.contains_key("tools.advanced") {
            click(ctx, app, "file.menu");
        }
        if !app.widget_rects.contains_key("management.open") {
            click(ctx, app, "tools.advanced");
        }
        click(ctx, app, "management.open");
        return;
    }
    if key == "project.materials" && !app.widget_rects.contains_key("setup.close") {
        click(ctx, app, "file.menu");
        click(ctx, app, "settings.project");
        click(ctx, app, "setup.tab.0");
        return;
    }
    if key == "import" && !app.widget_rects.contains_key("import") {
        if !app.widget_rects.contains_key("tools.advanced") {
            click(ctx, app, "file.menu");
        }
        if !app.widget_rects.contains_key("import") {
            click(ctx, app, "tools.advanced");
        }
        click(ctx, app, "import");
        return;
    }
    if key == "run.length" {
        click(ctx, app, "design.run_length");
        return;
    }
    if key == "room.ceiling" && !app.widget_rects.contains_key(key) {
        click(ctx, app, "design.ceiling");
        return;
    }
    if let Some(index) = key
        .strip_prefix("cabinet.drawer.")
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|_| !app.widget_rects.contains_key(key))
    {
        if !app.widget_rects.contains_key("cabinet.drawer_sizes") {
            click(ctx, app, "detail.back");
        }
        click(ctx, app, "cabinet.drawer_sizes");
        let front = app
            .session
            .project()
            .cabinet(app.cabinet_id.as_ref().unwrap())
            .unwrap()
            .2
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .nth(index)
            .unwrap()
            .id
            .clone();
        click(ctx, app, &format!("cabinet.drawer.{front}"));
        return;
    }
    if key.starts_with("layout.row.") && !app.widget_rects.contains_key(key) {
        click(ctx, app, "layout.fit_details");
    }
    if key.starts_with("part.") && !app.widget_rects.contains_key(key) {
        click(ctx, app, "file.menu");
        if !app.widget_rects.contains_key("panels.house") {
            click(ctx, app, "tools.advanced");
        }
        click(ctx, app, "panels.house");
        // Dismiss the menu before using the newly visible navigator.
        frame(
            ctx,
            app,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    if key == "cabinet.inspect" && !app.widget_rects.contains_key(key) {
        click(ctx, app, "cabinet.more");
    }
    if key == "add_run" {
        click(ctx, app, "space.add_wall_direct");
        return;
    }
    if key == "project.settings" {
        click(ctx, app, "file.menu");
        click(ctx, app, "settings.project");
        return;
    }
    if key == "cabinet.construction" {
        if !app.widget_rects.contains_key("cabinet.inspect") {
            click(ctx, app, "cabinet.more");
        }
        if !app.widget_rects.contains_key(key) {
            click(ctx, app, "cabinet.more");
        }
    }
    if key == "cabinet.arrangement" || key == "cabinet.fitting" {
        if !app.widget_rects.contains_key("cabinet.inspect") {
            click(ctx, app, "cabinet.more");
        }
        if !app.widget_rects.contains_key(key) {
            click(ctx, app, "cabinet.more");
        }
    }
    if key.starts_with("cabinet.pull") && !app.widget_rects.contains_key(key) {
        click(ctx, app, "cabinet.construction");
    }
    if key.starts_with("run.")
        && !app.widget_rects.contains_key(key)
        && !app.widget_rects.contains_key("space.run_details")
    {
        click(ctx, app, "space.menu");
        click(ctx, app, "space.run_details");
    }
    if (key.starts_with("front.") || key.starts_with("section."))
        && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "cabinet.arrangement");
    }
    if (key.starts_with("fridge.")
        || matches!(
            key,
            "cabinet.mount"
                | "cabinet.scribe_left"
                | "cabinet.scribe_right"
                | "cabinet.min_width"
                | "cabinet.max_width"
        ))
        && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "cabinet.fitting");
    }
    if matches!(
        key,
        "run.upper_auto"
            | "run.upper_stack"
            | "run.auto_upper_height"
            | "run.counter"
            | "run.top"
            | "run.upper_gap"
            | "run.ceiling_allowance"
    ) && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "wall.heights");
    }
    if key == "run.upper_stack" && !app.widget_rects.contains_key(key) {
        click(ctx, app, "wall.upper_construction");
    }
    if matches!(
        key,
        "run.platform_height" | "run.toe" | "run.support_spacing"
    ) && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "wall.bases");
    }
    // Let newly opened/closed windows finish positioning before locating a real pointer target.
    for _ in 0..4 {
        frame(ctx, app, vec![]);
    }
    if key.starts_with("insert.choice.") || key.starts_with("material.select.") {
        for _ in 0..12 {
            let target = app.widget_rects.get(key).copied();
            let viewport = app
                .widget_rects
                .get(if key.starts_with("material.select.") {
                    "settings.material.details.options"
                } else {
                    "insert.choices_viewport"
                })
                .copied();
            if let (Some(target), Some(viewport)) = (target, viewport) {
                if viewport.contains(target.center()) {
                    break;
                }
                let delta = if target.center().y > viewport.bottom() {
                    -180.
                } else {
                    180.
                };
                frame(
                    ctx,
                    app,
                    vec![
                        Event::PointerMoved(viewport.center()),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: Vec2::new(0., delta),
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
                for _ in 0..6 {
                    frame(ctx, app, vec![]);
                }
            } else {
                break;
            }
        }
    }
    // Scroll a real properties/tree viewport when a required input is below its visible area.
    for _ in 0..16 {
        let Some(target) = app.widget_rects.get(key).copied() else {
            break;
        };
        let p = target.center();
        if (115.0..=940.0).contains(&p.y) || p.x > 230. && p.x < 1300. {
            break;
        }
        let pointer = Pos2::new(p.x.clamp(20., 1615.), 500.);
        let delta = if p.y > 940. { -260. } else { 260. };
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pointer),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., delta),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..5 {
            frame(ctx, app, vec![]);
        }
    }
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
fn choose_preset(ctx: &egui::Context, app: &mut DesignerApp, preset: &str) {
    if !app.widget_rects.contains_key("insert.choice") {
        click(ctx, app, "design.add");
    }
    if preset == "upper" {
        click(ctx, app, "insert.band.upper");
    }
    click(ctx, app, "insert.choice");
    let choice = match preset {
        "three" => "ThreeDrawers",
        "sink" => "Sink",
        "upper" => "Upper",
        "doors" => "Doors",
        "drawer_doors" => "DrawerDoors",
        "tall" => "Tall",
        _ => panic!("Unknown preset"),
    };
    click(ctx, app, &format!("insert.choice.{choice}"));
}
fn add_preset(ctx: &egui::Context, app: &mut DesignerApp, preset: &str) {
    choose_preset(ctx, app, preset);
    click(ctx, app, "insert.add");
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
    let mut project = defaults::legacy_project();
    project.rooms.clear();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    assert_eq!(app.session.project().rooms.len(), 1);
    edit(&ctx, &mut app, "room.ceiling", "108");
    click(&ctx, &mut app, "add_run");
    assert_eq!(app.session.project().rooms[0].runs.len(), 1);
    add_preset(&ctx, &mut app, "three");
    assert_eq!(app.session.project().rooms[0].runs[0].cabinets.len(), 1);
    assert_eq!(app.workspace, Workspace::Elevation);
    let id = app.cabinet_id.clone().unwrap();
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.sections[0]
            .fronts
            .len(),
        3
    );
    click(&ctx, &mut app, "cabinet.inspect");
    assert!(app.widget_rects.contains_key("view.Front"));
    edit(&ctx, &mut app, "cabinet.width", "42 1/2");
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        "42 1/2".parse::<Length>().unwrap()
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        Length::whole(36)
    );
    click(&ctx, &mut app, "redo");
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        "42 1/2".parse::<Length>().unwrap()
    );
    for name in ["Front", "Back", "Left", "Right", "Top", "Bottom", "Section"] {
        click(&ctx, &mut app, &format!("view.{name}"));
        assert_eq!(app.workspace, Workspace::Cabinet);
        assert!(app.widget_rects.keys().any(|k| k.starts_with("drawing.")));
    }
    // A listed physical part opens the same dimensioned part inspection as a drawing hit.
    let part_id = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == id)
        .unwrap()
        .id
        .clone();
    click(&ctx, &mut app, &format!("part.{part_id}"));
    assert_eq!(app.selected, part_id);
    assert!(app.widget_rects.contains_key("part.edit_cabinet"));
    click(&ctx, &mut app, "part.edit_cabinet");
    assert_eq!(app.selected, id);
    add_preset(&ctx, &mut app, "sink");
    assert_eq!(
        app.session
            .project()
            .cabinet(app.cabinet_id.as_ref().unwrap())
            .unwrap()
            .2
            .kind,
        CabinetKind::Sink
    );
    assert!(
        !app.session.design().issues.is_empty(),
        "Missing sink data must remain visible"
    );
    let run = &app.session.project().rooms[0].runs[0];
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
    let mut project = defaults::legacy_project();
    project.rooms.clear();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_room");
    click(&ctx, &mut app, "add_run");
    add_preset(&ctx, &mut app, "three");
    let run_id = app.run_id.clone();
    click(&ctx, &mut app, &format!("tree.{run_id}"));
    let before = app.session.project().clone();
    click(&ctx, &mut app, "run.fit");
    assert!(
        app.widget_rects.contains_key("preview.apply"),
        "Run fitting must show a concrete preview"
    );
    assert_eq!(*app.session.project(), before);
    click(&ctx, &mut app, "preview.cancel");
    assert_eq!(*app.session.project(), before);
}

#[test]
fn appliance_reservation_drawer_inspection_and_deletion_leave_a_real_gap() {
    let ctx = egui::Context::default();
    let mut app = isolated_app(defaults::legacy_project());
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    click(&ctx, &mut app, "destination.Design");
    select_first_empty(&ctx, &mut app);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Dishwasher");
    assert!(
        app.session.project().rooms[0].runs[0]
            .appliance_openings
            .is_empty()
    );
    click(&ctx, &mut app, "insert.add");
    let opening = app.session.project().rooms[0].runs[0].appliance_openings[0].clone();
    assert_eq!(opening.width, Length::whole(24));
    add_preset(&ctx, &mut app, "three");
    let id = app.cabinet_id.clone().unwrap();
    assert!(app.session.project().cabinet(&id).unwrap().2.offset >= opening.offset + opening.width);
    let front = app.session.project().cabinet(&id).unwrap().2.sections[0].fronts[1]
        .id
        .clone();
    click(&ctx, &mut app, "cabinet.drawer.1");
    assert_eq!(app.selected, front);
    assert!(app.widget_rects.contains_key("drawer.front_height"));
    edit(&ctx, &mut app, "drawer.front_height", "10");
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.sections[0].fronts[1].height,
        Some(Length::whole(10))
    );
    click(&ctx, &mut app, "drawer.equalize");
    assert!(
        app.session.project().cabinet(&id).unwrap().2.sections[0]
            .fronts
            .iter()
            .all(|f| f.height.is_none() && f.opening_height.is_none())
    );
    click(&ctx, &mut app, "drawer.back");
    let offset = app.session.project().cabinet(&id).unwrap().2.offset;
    click(&ctx, &mut app, "cabinet.delete");
    assert!(app.session.project().cabinet(&id).is_none());
    assert_eq!(
        app.session.project().rooms[0].runs[0].appliance_openings[0],
        opening
    );
    assert!(
        sawdraft::layout::gaps(
            app.session.project(),
            &app.run_id,
            0,
            Length::ZERO,
            Length::whole(34)
        )
        .iter()
        .any(|g| g.start <= offset && g.end >= offset + Length::whole(36))
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(app.session.project().cabinet(&id).unwrap().2.offset, offset);
}

#[test]
fn canceling_new_appliance_clears_the_temporary_selection() {
    let ctx = egui::Context::default();
    let mut app = isolated_app(defaults::legacy_project());
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    click(&ctx, &mut app, "destination.Design");
    select_first_empty(&ctx, &mut app);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Refrigerator");
    click(&ctx, &mut app, "insert.cancel");
    assert!(
        app.session.project().rooms[0].runs[0]
            .appliance_openings
            .is_empty()
    );
    assert_eq!(app.selected, app.run_id);
}

#[test]
fn refrigerator_alignment_control_updates_the_saved_link() {
    let project = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let ctx = egui::Context::default();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "tree.example-fridge-upper");
    edit(&ctx, &mut app, "cabinet.width", "30");
    click(&ctx, &mut app, "fridge.align.Right");
    let cabinet = app
        .session
        .project()
        .cabinet("example-fridge-upper")
        .unwrap()
        .2;
    assert_eq!(cabinet.offset, Length::whole(102));
    assert_eq!(
        cabinet.above_appliance.as_ref().unwrap().alignment,
        sawdraft::model::Alignment::Right
    );
    edit(&ctx, &mut app, "fridge.top_height", "102");
    assert_eq!(
        app.session
            .project()
            .cabinet("example-fridge-upper")
            .unwrap()
            .2
            .height,
        Length::whole(29)
    );
}

#[test]
fn shopping_scope_stays_stable_until_an_explicit_target_is_chosen() {
    let project = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let first = project.rooms[0].runs[0].cabinets[0].id.clone();
    let ctx = egui::Context::default();
    let mut app = isolated_app(project);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, &format!("tree.{first}"));
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "scope.selector");
    click(&ctx, &mut app, &format!("target.cabinet.{first}"));
    fn visible_text(ctx: &egui::Context, app: &mut DesignerApp) -> String {
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1650., 1100.))),
                ..Default::default()
            },
            |ctx| app.show(ctx),
        );
        fn text(shape: &egui::Shape, out: &mut String) {
            match shape {
                egui::Shape::Text(t) => {
                    out.push_str(t.galley.text());
                    out.push('\n');
                }
                egui::Shape::Vec(shapes) => {
                    for s in shapes {
                        text(s, out)
                    }
                }
                _ => {}
            }
        }
        let mut out = String::new();
        for s in output.shapes {
            text(&s.shape, &mut out);
        }
        assert!(
            !out.contains("First use of widget ID"),
            "Duplicate interactive widget identity: {out}"
        );
        out
    }
    assert!(
        visible_text(&ctx, &mut app)
            .contains("Cabinet · Kitchen / Main sink run / Kitchen drawers")
    );
    click(&ctx, &mut app, "destination.Design");
    click(&ctx, &mut app, "tree.example-second");
    click(&ctx, &mut app, "destination.Shopping");
    assert!(
        visible_text(&ctx, &mut app)
            .contains("Cabinet · Kitchen / Main sink run / Kitchen drawers")
    );
    click(&ctx, &mut app, "scope.selector");
    click(&ctx, &mut app, "target.cabinet.example-second");
    assert!(
        visible_text(&ctx, &mut app)
            .contains("Cabinet · Kitchen / Main sink run / Second drawer cabinet")
    );
}

fn ux_text(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, out)
                }
            }
            _ => {}
        }
    }
    let mut out = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut out);
    }
    out
}
#[test]
fn rejected_dimensions_restore_accepted_value_and_are_not_retried() {
    let ctx = egui::Context::default();
    let mut app = isolated_app(defaults::legacy_project());
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    edit(&ctx, &mut app, "run.length", "60");
    add_preset(&ctx, &mut app, "three");
    let id = app.cabinet_id.clone().unwrap();
    let before = app.session.project().clone();
    edit(&ctx, &mut app, "cabinet.width", "80");
    assert_eq!(*app.session.project(), before);
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        Length::whole(36)
    );
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(
        text.contains("Not applied: 80") && text.contains("Accepted value: 36 in"),
        "{text}"
    );
    assert!(!text.contains("Accepted design has no issues"));
    assert!(app.widget_rects.contains_key("error.cabinet.width"));
    let saved = serde_json::to_string(app.session.project()).unwrap();
    assert_eq!(
        sawdraft::persistence::parse_project(&saved)
            .unwrap()
            .cabinet(&id)
            .unwrap()
            .2
            .width,
        Length::whole(36)
    );
    edit(&ctx, &mut app, "cabinet.width", "42");
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        Length::whole(42)
    );
    assert!(!app.widget_rects.contains_key("error.cabinet.width"));
    edit(&ctx, &mut app, "cabinet.depth", "nonsense");
    assert!(app.widget_rects.contains_key("error.cabinet.depth"));
    let accepted = app.session.project().clone();
    let run = app.run_id.clone();
    click(&ctx, &mut app, &format!("tree.{run}"));
    assert_eq!(accepted, *app.session.project());
    assert!(!app.widget_rects.keys().any(|k| k.starts_with("error.")));
}
#[test]
fn readable_units_and_untouched_fields_do_not_change_the_exact_design() {
    let ctx = egui::Context::default();
    let mut app = isolated_app(defaults::legacy_project());
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    add_preset(&ctx, &mut app, "three");
    click(&ctx, &mut app, "cabinet.drawer.1");
    let before = app.session.project().clone();
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("Assembled box outside"));
    assert!(text.contains('≈'));
    assert!(!text.contains("303/508"));
    click(&ctx, &mut app, "units.selector");
    click(&ctx, &mut app, "units.Millimeters");
    click(&ctx, &mut app, "setup.close");
    assert_eq!(before, *app.session.project());
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("mm"));
    click(&ctx, &mut app, "drawer.depth");
    ux_text(
        &ctx,
        &mut app,
        Vec2::new(1650., 1100.),
        vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(before, *app.session.project());
}
#[test]
fn minimum_window_keeps_canvas_and_essential_controls_reachable() {
    for size in [
        Vec2::new(1000., 700.),
        Vec2::new(1280., 800.),
        Vec2::new(1600., 1000.),
    ] {
        let project = sawdraft::persistence::parse_project(include_str!(
            "../examples/layout-refinements.cabinet.json"
        ))
        .unwrap();
        let ctx = egui::Context::default();
        let mut app = isolated_app(project);
        app.set_view_for_capture("elevation");
        for _ in 0..5 {
            ux_text(&ctx, &mut app, size, vec![]);
        }
        let canvas = app.widget_rects["drawing.canvas"];
        assert!(
            canvas.width() >= 450. && canvas.height() >= 180.,
            "size {size:?} canvas {canvas:?}"
        );
        assert!(!app.widget_rects.contains_key("save"));
        assert!(!app.widget_rects.contains_key("save.menu"));
        for key in [
            "design.add",
            "destination.Design",
            "destination.Plans",
            "destination.Shopping",
            "file.menu",
            "design.ceiling",
            "design.run_length",
            "drawing.fit",
        ] {
            let r = app.widget_rects[key];
            assert!(
                r.left() >= 0. && r.right() <= size.x && r.top() >= 0. && r.bottom() <= size.y,
                "{key} outside {size:?}: {r:?}"
            );
        }
    }
}

#[test]
fn one_contextual_kick_plate_can_be_customized_reset_and_undone() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let first = p.rooms[0].runs[0].cabinets[0].id.clone();
    let other = "example-second";
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("front");
    frame(&ctx, &mut app, vec![]);
    let original: Vec<_> = app
        .session
        .design()
        .parts
        .iter()
        .filter(|part| part.cabinet_id == other)
        .map(|part| {
            (
                part.id.clone(),
                sawdraft::application::part_fingerprint(part),
            )
        })
        .collect();
    click(&ctx, &mut app, "base.panel");
    click(&ctx, &mut app, "base.customize");
    let key = format!("layout.platform.platform-{first}.height");
    edit(&ctx, &mut app, &key, "5");
    assert_eq!(
        sawdraft::placement::base_height(
            &app.session.project().rooms[0].runs[0],
            app.session.project().cabinet(&first).unwrap().2
        ),
        Length::whole(5)
    );
    for (id, fingerprint) in &original {
        let after = app
            .session
            .design()
            .parts
            .iter()
            .find(|part| part.id == *id)
            .unwrap();
        assert_eq!(*fingerprint, sawdraft::application::part_fingerprint(after));
    }
    assert!(app.widget_rects["drawing.canvas"].height() > 400.);
    click(&ctx, &mut app, "base.reset");
    assert_eq!(
        sawdraft::placement::base_height(
            &app.session.project().rooms[0].runs[0],
            app.session.project().cabinet(&first).unwrap().2
        ),
        Length::whole(4)
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        sawdraft::placement::base_height(
            &app.session.project().rooms[0].runs[0],
            app.session.project().cabinet(&first).unwrap().2
        ),
        Length::whole(5)
    );
}
#[test]
fn guided_appliance_controls_do_not_offer_duplicate_refrigerator_uppers() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("elevation");
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "tree.example-fridge");
    assert!(
        !app.widget_rects
            .contains_key("layout.opening.add_fridge_upper")
    );
    let key = app
        .widget_rects
        .keys()
        .find(|key| key.contains("inspect") && key.contains("fridge"))
        .cloned()
        .expect("Existing upper navigation");
    click(&ctx, &mut app, &key);
    assert_eq!(app.cabinet_id.as_deref(), Some("example-fridge-upper"));
}
#[test]
fn accepted_save_does_not_capture_a_rejected_dimension() {
    let ctx = egui::Context::default();
    let dir = std::env::temp_dir().join(format!("ux-save-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("kitchen.cabinet.json");
    // Bind the destination through the GUI constructor so Session owns the same
    // file it will save. Assigning session.path alone bypasses that ownership.
    let mut app = DesignerApp::new(defaults::legacy_project(), Some(path.clone()));
    // This exercises keyboard Save, not the periodic worker. A real
    // clock made this race autosave on slower CI runners. Autosave with rejected
    // drafts is covered separately in automatic_project_save_ui.rs.
    app.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    edit(&ctx, &mut app, "run.length", "60");
    add_preset(&ctx, &mut app, "three");
    let id = app.cabinet_id.clone().unwrap();
    edit(&ctx, &mut app, "cabinet.width", "80");
    assert!(app.widget_rects.contains_key("error.cabinet.width"));
    assert_eq!(
        app.session.project().cabinet(&id).unwrap().2.width,
        Length::whole(36)
    );
    assert!(
        !path.exists(),
        "Only the Save shortcut should publish this file"
    );
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    let saved = sawdraft::persistence::load_project(&path).unwrap();
    assert_eq!(saved.cabinet(&id).unwrap().2.width, Length::whole(36));
    assert_eq!(&saved, app.session.project());
    assert!(!app.session.dirty, "Manual Save must complete successfully");
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn contextual_base_and_drawer_part_follow_selected_display_units() {
    let mut p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    sawdraft::layout::materialize_platforms(&mut p);
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("front");
    frame(&ctx, &mut app, vec![]);
    let before = app.session.project().clone();
    click(&ctx, &mut app, "units.selector");
    click(&ctx, &mut app, "units.Millimeters");
    click(&ctx, &mut app, "setup.close");
    click(&ctx, &mut app, "base.panel");
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("101.60 mm high"), "{text}");
    assert_eq!(before, *app.session.project());
    let part = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.role == "drawer-side")
        .unwrap()
        .id
        .clone();
    click(&ctx, &mut app, &format!("part.{part}"));
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("Calculated raw blank") && text.contains("mm"));
    assert!(!text.contains("303/508"));
    assert_eq!(before, *app.session.project());
}

fn select_first_empty(ctx: &egui::Context, app: &mut DesignerApp) {
    let gap = sawdraft::layout::gaps(
        app.session.project(),
        &app.run_id,
        0,
        Length::ZERO,
        Length::whole(36),
    )[0]
    .clone();
    click(
        ctx,
        app,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
}

#[test]
fn add_here_honors_the_clicked_later_space_and_allows_tweaking_before_commit() {
    use sawdraft::model::{Cabinet, Run, RunKind};
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Chosen run", RunKind::Wall);
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Middle");
    c.offset = Length::whole(48);
    c.width = Length::whole(36);
    run.cabinets.push(c);
    let runid = run.id.clone();
    p.rooms[0].runs.push(run);
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("elevation");
    frame(&ctx, &mut app, vec![]);
    let gap = sawdraft::layout::gaps(
        app.session.project(),
        &runid,
        0,
        Length::ZERO,
        Length::whole(36),
    )[1]
    .clone();
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Dishwasher");
    let before = app.session.project().clone();
    edit(&ctx, &mut app, "insert.width", "80");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(*app.session.project(), before);
    edit(&ctx, &mut app, "insert.width", "24");
    edit(&ctx, &mut app, "insert.offset", "90");
    click(&ctx, &mut app, "insert.add");
    let o = &app.session.project().rooms[0].runs[0].appliance_openings[0];
    assert_eq!(o.offset, Length::whole(90));
    assert_eq!(o.width, Length::whole(24));
    assert_eq!(
        app.session.project().rooms[0].runs[0].cabinets,
        before.rooms[0].runs[0].cabinets
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        app.session.project().rooms[0].runs[0]
            .appliance_openings
            .len(),
        0
    );
}
#[test]
fn reserved_space_add_here_has_no_appliance_form_or_parts() {
    let ctx = egui::Context::default();
    let mut app = isolated_app(defaults::legacy_project());
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "add_run");
    select_first_empty(&ctx, &mut app);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Reserved");
    edit(&ctx, &mut app, "insert.width", "24");
    click(&ctx, &mut app, "insert.add");
    let o = &app.session.project().rooms[0].runs[0].appliance_openings[0];
    assert!(o.reserved_space);
    assert!(app.session.design().parts.is_empty() && app.session.design().hardware.is_empty());
    assert!(!app.widget_rects.contains_key("layout.opening.body_width"));
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("no cabinet parts, hardware, or purchase cost"));
}

#[test]
fn selected_small_space_blocks_sidebar_fallback_and_can_be_fitted_in_details() {
    use sawdraft::model::{Cabinet, Run, RunKind};
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Measured run", RunKind::Wall);
    run.length = Length::whole(132);
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Middle");
    c.offset = Length::whole(48);
    c.width = Length::whole(60);
    run.cabinets.push(c);
    let runid = run.id.clone();
    p.rooms[0].runs.push(run);
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("elevation");
    frame(&ctx, &mut app, vec![]);
    let gap = sawdraft::layout::gaps(
        app.session.project(),
        &runid,
        0,
        Length::ZERO,
        Length::whole(36),
    )[1]
    .clone();
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
    let before = app.session.project().clone();
    choose_preset(&ctx, &mut app, "three");
    assert_eq!(before, *app.session.project());
    assert!(
        app.widget_rects.contains_key("insert.width"),
        "Narrow selected space opens sizing dialog"
    );
    edit(&ctx, &mut app, "insert.width", "80");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(before, *app.session.project());
    edit(&ctx, &mut app, "insert.width", "24");
    click(&ctx, &mut app, "insert.add");
    let cab = app
        .session
        .project()
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(cab.width, Length::whole(24));
    assert_eq!(cab.offset, Length::whole(108));
}

#[test]
fn canceling_an_island_draft_allows_a_new_face_without_reusing_its_space() {
    use sawdraft::model::{Cabinet, Run, RunKind};
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Island", RunKind::Island);
    run.length = Length::whole(144);
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Middle");
    c.offset = Length::whole(48);
    run.cabinets.push(c);
    let runid = run.id.clone();
    p.rooms[0].runs.push(run);
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    app.set_view_for_capture("elevation");
    frame(&ctx, &mut app, vec![]);
    let gap = sawdraft::layout::gaps(
        app.session.project(),
        &runid,
        0,
        Length::ZERO,
        Length::whole(36),
    )[1]
    .clone();
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
    let before = app.session.project().clone();
    click(&ctx, &mut app, "insert.cancel");
    click(&ctx, &mut app, "layout.row.1");
    assert_eq!(before, *app.session.project());
    // Choosing a new target on Face 2 restores the normal Add here workflow.
    let gap = sawdraft::layout::gaps(
        app.session.project(),
        &runid,
        1,
        Length::ZERO,
        Length::whole(36),
    )[0]
    .clone();
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    click(&ctx, &mut app, "insert.add");
    let c = app
        .session
        .project()
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(c.row, 1);
    assert_eq!(c.offset, Length::ZERO);
}

#[test]
fn persona_destinations_are_pure_and_keep_tools_in_their_task() {
    use sawdraft::ui::Destination;
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let mut app = isolated_app(p);
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    let before = app.session.project().clone();
    for (key, destination) in [
        ("Materials", Destination::Shopping),
        ("Workshop", Destination::Plans),
        ("Progress", Destination::Progress),
        ("Design", Destination::Design),
    ] {
        click(&ctx, &mut app, &format!("destination.{key}"));
        assert_eq!(app.destination, destination);
        assert_eq!(
            *app.session.project(),
            before,
            "Navigation never changes project data"
        );
        assert!(
            !app.widget_rects.keys().any(|k| k.starts_with("preset.")),
            "No permanent preset catalog"
        );
        if destination != Destination::Design {
            assert!(!app.widget_rects.contains_key("design.add"));
            assert!(!app.widget_rects.contains_key("add_run"));
        }
        if destination == Destination::Plans {
            click(&ctx, &mut app, "workshop.tab.assembly");
            assert_eq!(*app.session.project(), before);
        }
        if destination == Destination::Progress {
            let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
            assert!(
                text.contains("unconfirmed") && text.contains("Pending orders are unavailable"),
                "{text}"
            );
        }
    }
    let mut p = defaults::legacy_project();
    p.rooms.clear();
    app = isolated_app(p);
    frame(&ctx, &mut app, vec![]);
    let empty = app.session.project().clone();
    for key in ["Materials", "Workshop", "Progress", "Design"] {
        click(&ctx, &mut app, &format!("destination.{key}"));
        assert_eq!(*app.session.project(), empty);
    }
}

#[test]
fn explicit_inspection_returns_to_workshop_and_design_camera_without_editing() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let first = p.rooms[0].runs[0].cabinets[0].id.clone();
    let mut app = isolated_app(p);
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, &format!("tree.{first}"));
    let center = app.widget_rects["drawing.canvas"].center();
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(center),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., 120.),
                modifiers: Modifiers::NONE,
            },
        ],
    );
    for _ in 0..60 {
        frame(&ctx, &mut app, vec![]);
    }
    let bounds = app.widget_rects[&format!("drawing.{first}")];
    let before = app.session.project().clone();
    click(&ctx, &mut app, "cabinet.inspect");
    assert_eq!(app.workspace, Workspace::Cabinet);
    click(&ctx, &mut app, "detail.back");
    for _ in 0..8 {
        frame(&ctx, &mut app, vec![]);
    }
    assert_eq!(app.workspace, Workspace::Elevation);
    let restored = app.widget_rects[&format!("drawing.{first}")];
    assert!(
        (restored.width() - bounds.width()).abs() < 0.1,
        "{bounds:?} -> {restored:?}"
    );
    assert_eq!(*app.session.project(), before);
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "workshop.tab.assembly");
    click(
        &ctx,
        &mut app,
        &format!("workshop.assembly.cabinet.{first}"),
    );
    assert_eq!(app.workspace, Workspace::Cabinet);
    click(&ctx, &mut app, "detail.back");
    assert_eq!(app.destination, sawdraft::ui::Destination::Plans);
    assert_eq!(app.workshop_tab, sawdraft::ui::WorkshopTab::Assembly);
    assert_eq!(*app.session.project(), before);
}

#[test]
fn deleting_a_report_target_requires_an_explicit_new_target() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let first = p.rooms[0].runs[0].cabinets[0].id.clone();
    let ctx = egui::Context::default();
    let mut app = isolated_app(p);
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "scope.selector");
    click(&ctx, &mut app, &format!("target.cabinet.{first}"));
    click(&ctx, &mut app, "destination.Design");
    click(&ctx, &mut app, &format!("tree.{first}"));
    click(&ctx, &mut app, "cabinet.delete");
    assert!(app.session.project().cabinet(&first).is_none());
    let after = app.session.project().clone();
    click(&ctx, &mut app, "destination.Shopping");
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("Target no longer exists"), "{text}");
    click(&ctx, &mut app, "scope.selector");
    click(&ctx, &mut app, "target.project");
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(!text.contains("Target no longer exists"));
    assert_eq!(*app.session.project(), after);
}

#[test]
fn changed_handoff_rows_have_unique_controls_and_keep_started_quantities() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let mut app = isolated_app(p);
    let id = app.session.project().rooms[0].runs[0].cabinets[0]
        .id
        .clone();
    let part = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == id && p.id.ends_with("-front") && p.role == "platform")
        .unwrap()
        .id
        .clone();
    app.session.record_part_quantities(&part, 1, 0).unwrap();
    app.session.record_handoff().unwrap();
    let mut changed = app.session.project().clone();
    let c = changed.cabinet_mut(&id).unwrap();
    c.width = c.width - Length::whole(1);
    let preview = app.session.preview_project(changed);
    app.session.apply(preview).unwrap();
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "destination.Progress");
    click(&ctx, &mut app, "progress.changed_parts");
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(!text.contains("First use of widget ID"), "{text}");
    assert!(text.contains("SOURCE CHANGED"));
    assert!(text.contains("already started"));
    assert_eq!(app.session.project().progress[&part].quantities(1), (1, 0));
    assert!(!sawdraft::project_work::handoff_is_current(
        app.session.project(),
        app.session.design()
    ));
}

#[test]
fn removed_started_parts_remain_visible_to_the_builder_without_a_handoff() {
    let p = sawdraft::persistence::parse_project(include_str!(
        "../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    let mut app = isolated_app(p);
    let id = app.session.project().rooms[0].runs[0].cabinets[0]
        .id
        .clone();
    let part = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == id && p.ready)
        .unwrap()
        .clone();
    app.session.record_part_quantities(&part.id, 1, 0).unwrap();
    let mut next = app.session.project().clone();
    next.rooms[0].runs[0].cabinets.retain(|c| c.id != id);
    app.session
        .apply(app.session.preview_project(next))
        .unwrap();
    assert!(app.session.project().workshop_handoff.is_none());
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "destination.Progress");
    click(&ctx, &mut app, "workshop.removed_work");
    let text = ux_text(&ctx, &mut app, Vec2::new(1650., 1100.), vec![]);
    assert!(text.contains("original dimensions"));
    assert!(text.contains(&part.name));
    assert!(!text.contains("First use of widget ID"));
    assert!(
        !app.widget_rects
            .contains_key(&format!("workshop.progress.{}.record", part.id))
    );
    assert!(
        app.widget_rects
            .contains_key(&format!("workshop.progress.{}.correction.open", part.id))
    );
}
#[test]
fn inspecting_an_unconfigured_hardwood_never_changes_the_design() {
    let mut p = defaults::legacy_project();
    let mut material = p.material("poplar").unwrap().clone();
    material.id = "maple".into();
    material.name = "Maple".into();
    material.purchase_allowance_percent = 300.;
    p.materials.push(material);
    let mut app = isolated_app(p);
    app.selected = app.session.project().id.clone();
    let before = app.session.project().clone();
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "project.materials");
    click(&ctx, &mut app, "project.materials");
    click(&ctx, &mut app, "material.select");
    click(&ctx, &mut app, "material.select.maple");
    for _ in 0..5 {
        frame(&ctx, &mut app, vec![]);
    }
    assert!(app.widget_rects.contains_key("material.maple.name"));
    assert_eq!(
        *app.session.project(),
        before,
        "Rendering valid material settings must not insert defaults, clamp allowance, or revise the project"
    );
    assert!(
        !app.session
            .project()
            .hardwood_purchasing
            .contains_key("maple")
    );
}
