#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{defaults, measure::Length, model::*, ui::DesignerApp};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn app() -> DesignerApp {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Kitchen wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("120");
    p.rooms[0].runs = vec![run];
    let mut a = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("cleanup-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    a
}
// Content assertions wait for the real asynchronous reports. Blocked-worker
// responsiveness is exercised separately by ui::report_job_tests.
fn frame(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let mut text = raw_frame(ctx, a, size, events);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while a.report_work_pending() {
        assert!(
            std::time::Instant::now() < deadline,
            "report did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
        text = raw_frame(ctx, a, size, vec![]);
    }
    if text.contains("Preparing this report") {
        text = raw_frame(ctx, a, size, vec![]);
    }
    text
}
fn raw_frame(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let modifiers = events
        .iter()
        .rev()
        .find_map(|e| match e {
            Event::Key { modifiers, .. } | Event::PointerButton { modifiers, .. } => {
                Some(*modifiers)
            }
            _ => None,
        })
        .unwrap_or_default();
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            modifiers,
            events,
            ..Default::default()
        },
        |ctx| a.show(ctx),
    );
    fn collect(s: &egui::Shape, t: &mut String) {
        match s {
            egui::Shape::Text(x) => {
                t.push_str(x.galley.text());
                t.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, t)
                }
            }
            _ => {}
        }
    }
    let mut t = String::new();
    for s in out.shapes {
        collect(&s.shape, &mut t);
    }
    t
}
fn settle(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2) -> String {
    let mut t = String::new();
    for _ in 0..5 {
        t = frame(ctx, a, size, vec![]);
    }
    assert!(
        !t.contains("First use of widget ID"),
        "Duplicate control identifier: {t}"
    );
    t
}
fn click(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, key: &str) {
    settle(ctx, a, size);
    for _ in 0..20 {
        let target = *a
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("Missing {key}: {:?}", a.widget_rects.keys()));
        let viewport = if key.starts_with("setup.profile.") && key.split('.').count() > 4 {
            a.widget_rects.get("settings.material.options")
        } else if key.starts_with("material.select.") {
            a.widget_rects.get("settings.material.details.options")
        } else if key.starts_with("settings.profile.") {
            a.widget_rects.get("settings.profile.options")
        } else if key.starts_with("catalog.hardware.") && key.ends_with(".open") {
            a.widget_rects.get("catalog.hardware.list")
        } else if key.starts_with("catalog.stock.") && key.ends_with(".open") {
            a.widget_rects.get("catalog.stock.list")
        } else if key.starts_with("room.") && a.widget_rects.contains_key("design.rooms.viewport") {
            a.widget_rects.get("design.rooms.viewport")
        } else if key == "settings.profile"
            || key.starts_with("setup.")
            || key.starts_with("material.")
            || key.starts_with("price.")
            || key.starts_with("catalog.")
            || key.starts_with("stock.")
        {
            a.widget_rects.get("setup.viewport")
        } else if matches!(
            key,
            "plans.recorded_work" | "plans.checks" | "plans.inspect-part"
        ) || key.starts_with("plans.part-select.")
        {
            a.widget_rects.get("workshop.viewport")
        } else if key.starts_with("insert.choice.") {
            a.widget_rects.get("insert.choices_viewport")
        } else if (key.starts_with("insert.")
            || key.starts_with("full.insert.")
            || key.starts_with("bookcase.insert.")
            || key == "preset.vanity")
            && !matches!(
                key,
                "insert.add"
                    | "insert.cancel"
                    | "insert.choice"
                    | "insert.separate_elevation"
                    | "insert.room_position"
            )
        {
            a.widget_rects.get("insert.viewport")
        } else if (key.starts_with("full.")
            || key.starts_with("cabinet.")
            || key.starts_with("construction.")
            || key.starts_with("profile.")
            || key.starts_with("selection.only.")
            || key.starts_with("bookcase.")
            || key.starts_with("crown.") && !key.starts_with("crown.style.")
            || key.starts_with("upper.")
            || key.starts_with("site.")
            || key.starts_with("fridge.")
            || key.starts_with("clearance.")
            || key.starts_with("drawer.")
                && !key.contains(".option.")
                && !key.ends_with(".inherit")
            || key.starts_with("wall.")
            || key.starts_with("run.")
            || key.starts_with("room.record.")
            || key.starts_with("room.area.")
            || matches!(
                key,
                "room.name"
                    | "room.width"
                    | "room.depth"
                    | "room.ceiling"
                    | "room.add_wall"
                    | "room.add_island"
            )
            || key.starts_with("sink.")
            || key.starts_with("front.")
            || key.starts_with("section.")
            || key.starts_with("shelf.")
            || key.starts_with("opening.zone.")
            || key.starts_with("opening.panel.")
            || key == "opening.extras"
            || key.starts_with("layout.opening.")
            || key.starts_with("layout.alignment."))
            && !matches!(
                key,
                "run.opposing"
                    | "cabinet.delete"
                    | "cabinet.duplicate"
                    | "layout.opening.duplicate"
                    | "layout.opening.delete"
            )
        {
            a.widget_rects.get("details.viewport")
        } else if key.starts_with("cutting.excluded.") {
            a.widget_rects.get("cutting.viewport")
        } else if key.starts_with("shopping.") {
            a.widget_rects.get("shopping.viewport")
        } else if key == "part.shelf_supports" {
            a.widget_rects.get("details.viewport")
        } else if key.starts_with("progress.") {
            a.widget_rects.get("progress.viewport")
        } else if key.starts_with("part.") {
            a.widget_rects.get("workshop.viewport")
        } else {
            None
        }
        .copied();
        let Some(view) = viewport else {
            break;
        };
        if view.contains(target.center()) {
            break;
        }
        frame(
            ctx,
            a,
            size,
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
        settle(ctx, a, size);
    }
    let p = a.widget_rects[key].center();
    assert!(
        Rect::from_min_size(Pos2::ZERO, size).contains(p),
        "{key} outside screen at {p:?}, cutting viewport {:?}",
        a.widget_rects.get("cutting.viewport")
    );
    for pressed in [true, false] {
        frame(
            ctx,
            a,
            size,
            vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    settle(ctx, a, size);
    if let Some(dir) = std::env::var_os("SAWDRAFT_AUDIT_TRACE_DIR") {
        use std::io::Write;
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let test = std::thread::current()
            .name()
            .unwrap_or("unknown")
            .replace([':', '/', '\\'], "_");
        let entry = serde_json::json!({"key":key,"width":size.x,"height":size.y,"revision":a.session.project().revision,"room":a.room_id,"run":a.run_id,"selected":a.selected,"rooms":a.session.project().rooms.len(),"cabinets":a.session.project().rooms.iter().flat_map(|r|&r.runs).map(|r|r.cabinets.len()).sum::<usize>(),"visible_keys":a.widget_rects.keys().collect::<Vec<_>>()});
        writeln!(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(dir.join(format!("{test}.jsonl")))
                .unwrap(),
            "{entry}"
        )
        .unwrap();
    }
}
fn edit(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, key: &str, value: &str) {
    click(ctx, a, size, key);
    frame(
        ctx,
        a,
        size,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    command: true,
                    ctrl: true,
                    ..Default::default()
                },
            },
            Event::Text(value.into()),
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    settle(ctx, a, size);
}
fn add_drawers(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2) -> String {
    settle(ctx, a, size);
    click(ctx, a, size, "design.add");
    let text = settle(ctx, a, size);
    assert!(
        text.contains("119 1/2 in") && text.contains("fitting allowance"),
        "{text}"
    );
    assert!(a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
    assert!(a.widget_rects.contains_key("insert.category.1"));
    assert!(!a.widget_rects.contains_key("insert.choice.Refrigerator"));
    click(ctx, a, size, "insert.choice.ThreeDrawers");
    edit(ctx, a, size, "insert.width", "30");
    click(ctx, a, size, "insert.add");
    a.cabinet_id.clone().unwrap()
}
#[test]
fn grouped_insertion_single_editor_and_delete_refill_work_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        assert_eq!(a.session.project().cabinet(&id).unwrap().2.width, l("30"));
        let text = settle(&ctx, &mut a, size);
        assert!(!text.contains("Advanced cabinet settings"));
        assert!(!a.widget_rects.contains_key("bookcase.add_above"));
        assert!(
            a.widget_rects["cabinet.drawer_sizes"].top()
                < a.widget_rects["cabinet.add_above"].top()
        );
        let canvas_width = a.widget_rects["drawing.canvas"].width();
        click(&ctx, &mut a, size, "cabinet.construction");
        let text = settle(&ctx, &mut a, size);
        assert!(
            (a.widget_rects["drawing.canvas"].width() - canvas_width).abs() < 0.1,
            "Opening settings must keep the drawing width stable"
        );
        assert!(
            text.lines().filter(|s| *s == "Width").count() <= 1,
            "{text}"
        );
        assert!(!text.contains("house-face-frame-v1"));
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "destination.Plans");
        click(&ctx, &mut a, size, "destination.Shopping");
        click(&ctx, &mut a, size, "destination.Design");
        assert_eq!(*a.session.project(), before);
        click(&ctx, &mut a, size, "cabinet.delete");
        assert!(a.session.project().cabinet(&id).is_none());
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice");
        click(&ctx, &mut a, size, "insert.category.1");
        assert!(a.widget_rects.contains_key("insert.choice.Dishwasher"));
        assert!(!a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        edit(&ctx, &mut a, size, "insert.width", "24");
        click(&ctx, &mut a, size, "insert.add");
        let r = &a.session.project().rooms[0].runs[0];
        assert!(r.cabinets.is_empty());
        assert_eq!(r.appliance_openings[0].width, l("24"));
    }
}
#[test]
fn material_setup_is_explicit_preserves_geometry_and_blocks_background_delete() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.0");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Plywood") && text.contains("Custom cabinet choices stay in place"));
        for scope in ["project", "base", "upper", "full_height", "bookcase"] {
            assert!(
                a.widget_rects
                    .contains_key(&format!("plywood.{scope}.general"))
            );
        }
        assert!(!a.widget_rects.contains_key("material.ply34.name"));
        assert_eq!(*a.session.project(), before);
        frame(
            &ctx,
            &mut a,
            size,
            vec![Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(a.session.project().cabinet(&id).is_some());
        click(&ctx, &mut a, size, "project.materials");
        edit(&ctx, &mut a, size, "material.ply34.name", "Walnut plywood");
        assert_eq!(
            a.session.project().material("ply34").unwrap().name,
            "Walnut plywood"
        );
        assert_eq!(a.session.project().rooms, before.rooms);
        click(&ctx, &mut a, size, "setup.tab.2");
        assert!(
            a.widget_rects
                .contains_key("profile.house-face-frame-v1.frame")
        );
        assert!(
            a.widget_rects
                .contains_key("setup.profile.house-face-frame-v1.case")
        );
        click(&ctx, &mut a, size, "setup.close");
        click(&ctx, &mut a, size, "destination.Shopping");
        click(&ctx, &mut a, size, "project.catalog");
        assert!(settle(&ctx, &mut a, size).contains("Enter prices"));
        assert!(!a.widget_rects.contains_key("material.ply34.name"));
    }
}
#[test]
fn room_creation_and_fitting_settings_have_named_visible_routes() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.room");
    click(&ctx, &mut a, size, "space.add_room");
    assert_eq!(a.session.project().rooms.len(), 2);
    let text = settle(&ctx, &mut a, size);
    assert!(
        text.contains("Room settings")
            && !text.contains("in Layout")
            && !text.contains("Source specification")
    );
    click(&ctx, &mut a, size, "space.add_wall_direct");
    edit(&ctx, &mut a, size, "design.run_length", "120");
    click(&ctx, &mut a, size, "design.add");
    click(&ctx, &mut a, size, "insert.fitting");
    click(&ctx, &mut a, size, "insert.edit_fitting");
    assert!(a.widget_rects.contains_key("run.allowance"));
    edit(&ctx, &mut a, size, "run.allowance", "1");
    assert_eq!(
        a.session.project().rooms[1].runs[0].fitting_allowance,
        l("1")
    );
}

#[test]
fn material_choices_edit_the_selected_build_method_and_reach_calculated_parts() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut p = app().session.project().clone();
        let mut wood = p.material("ply34").unwrap().clone();
        wood.id = "birch-ply".into();
        wood.name = "Birch plywood".into();
        p.materials.push(wood);
        let mut second = p.profiles[0].clone();
        second.id = "garage-method".into();
        second.name = "Garage build method".into();
        p.profiles.push(second);
        let mut a = with_project(p);
        let id = add_drawers(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.2");
        click(&ctx, &mut a, size, "settings.profile");
        click(&ctx, &mut a, size, "settings.profile.garage-method");
        click(&ctx, &mut a, size, "setup.profile.garage-method.case");
        click(
            &ctx,
            &mut a,
            size,
            "setup.profile.garage-method.case.birch-ply",
        );
        assert_eq!(a.session.project().profiles[0], before.profiles[0]);
        let text = settle(&ctx, &mut a, size);
        assert_eq!(
            a.session.project().profiles[1].case_material,
            "birch-ply",
            "{text}"
        );
        assert!(
            a.session
                .design()
                .parts
                .iter()
                .filter(|p| p.cabinet_id == id && p.role == "case-side")
                .all(|p| p.material_id == "ply34")
        );
        click(&ctx, &mut a, size, "settings.profile");
        click(&ctx, &mut a, size, "settings.profile.house-face-frame-v1");
        click(&ctx, &mut a, size, "setup.profile.house-face-frame-v1.case");
        click(
            &ctx,
            &mut a,
            size,
            "setup.profile.house-face-frame-v1.case.birch-ply",
        );
        let sides: Vec<_> = a
            .session
            .design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == id && p.role == "case-side")
            .collect();
        assert_eq!(sides.len(), 2);
        assert!(sides.iter().all(|p| p.material_id == "birch-ply"));
        assert_eq!(a.session.project().rooms, before.rooms);
        let roundtrip = sawdraft::persistence::parse_project(
            &serde_json::to_string(a.session.project()).unwrap(),
        )
        .unwrap();
        assert_eq!(&roundtrip, a.session.project());
        click(&ctx, &mut a, size, "setup.close");
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().profiles[0], before.profiles[0]);
        assert_eq!(a.session.project().profiles[1].case_material, "birch-ply");
    }
}

#[test]
fn flat_settings_navigation_and_single_item_editors_do_not_change_saved_choices() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let before = a.session.project().clone();
        let hardware = before.hardware[0].id.clone();
        let stock = before.stocks[0].id.clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.0");
        for key in [
            "project.materials",
            "settings.material.choices",
            "setup.tab.1",
            "project.hardware",
        ] {
            click(&ctx, &mut a, size, key);
            assert_eq!(a.session.project(), &before);
            assert!(
                Rect::from_min_size(Pos2::ZERO, size).contains_rect(a.widget_rects["setup.close"]),
                "Done is hidden after {key}: {:?}",
                a.widget_rects["setup.close"]
            );
        }
        click(
            &ctx,
            &mut a,
            size,
            &format!("catalog.hardware.{hardware}.open"),
        );
        let names: Vec<_> = a
            .widget_rects
            .keys()
            .filter(|key| key.starts_with("catalog.hardware.") && key.ends_with(".name"))
            .collect();
        assert_eq!(names.len(), 1);
        assert!(
            a.widget_rects
                .contains_key(&format!("catalog.hardware.{hardware}.name"))
        );
        for key in [
            "settings.hardware.choices",
            "setup.tab.2",
            "setup.tab.3",
            "project.stocks",
        ] {
            click(&ctx, &mut a, size, key);
            assert_eq!(a.session.project(), &before);
        }
        click(&ctx, &mut a, size, &format!("catalog.stock.{stock}.open"));
        let names: Vec<_> = a
            .widget_rects
            .keys()
            .filter(|key| key.starts_with("catalog.stock.") && key.ends_with(".name"))
            .collect();
        assert_eq!(names.len(), 1);
        assert_eq!(a.session.project(), &before);
        click(&ctx, &mut a, size, "settings.saw");
        click(&ctx, &mut a, size, "setup.close");
        assert_eq!(a.session.project(), &before);
    }
}

#[test]
fn choosing_a_shared_construction_method_replaces_a_local_override() {
    let size = Vec2::new(1600., 1000.);
    let ctx = egui::Context::default();
    let mut a = app();
    let mut alternative = a.session.project().profiles[0].clone();
    alternative.id = "alternate".into();
    alternative.name = "Alternate frame".into();
    let mut p = a.session.project().clone();
    p.profiles.push(alternative);
    a.session = sawdraft::application::Session::new(p);
    let id = add_drawers(&ctx, &mut a, size);
    let mut local = a.session.project().profiles[0].clone();
    local.name = "Local frame".into();
    local.frame_width = l("2");
    let mut p = a.session.project().clone();
    p.cabinet_mut(&id).unwrap().profile_override = Some(local);
    a.session = sawdraft::application::Session::new(p);
    click(&ctx, &mut a, size, "cabinet.construction");
    click(&ctx, &mut a, size, "cabinet.profile");
    click(&ctx, &mut a, size, "cabinet.profile.alternate");
    let c = a.session.project().cabinet(&id).unwrap().2;
    assert_eq!(c.profile_id, "alternate");
    assert!(c.profile_override.is_none());
    assert_eq!(c.width, l("30"));
}

#[test]
fn switching_from_appliances_to_uppers_resets_the_choice_category() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice");
        click(&ctx, &mut a, size, "insert.category.1");
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        click(&ctx, &mut a, size, "insert.band.upper");
        click(&ctx, &mut a, size, "insert.choice");
        assert!(a.widget_rects.contains_key("insert.choice.Upper"));
        assert!(a.widget_rects.contains_key("insert.category.1"));
        assert!(!a.widget_rects.contains_key("insert.choice.Dishwasher"));
        assert_eq!(*a.session.project(), before);
        click(&ctx, &mut a, size, "insert.choice.Upper");
        click(&ctx, &mut a, size, "insert.add");
        let run = &a.session.project().rooms[0].runs[0];
        assert!(run.appliance_openings.is_empty());
        assert_eq!(run.cabinets[0].kind, CabinetKind::Upper);
        assert_eq!(run.cabinets[0].mount_height, l("54"));
    }
}

#[test]
fn wall_fit_is_compact_and_wall_heights_use_the_local_ceiling() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let mut p = a.session.project().clone();
        p.rooms[0].runs[0].ceiling_override = Some(l("96"));
        a.session = sawdraft::application::Session::new(p);
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "layout.fit_details");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("119 1/2 in free of 120 in"), "{text}");
        assert!(!text.contains("Choose empty space") && !text.contains("Advanced arrangement"));
        click(&ctx, &mut a, size, "fit.settings");
        click(&ctx, &mut a, size, "wall.heights");
        click(&ctx, &mut a, size, "run.ceiling_allowance");
        let view = a.widget_rects["details.viewport"];
        frame(
            &ctx,
            &mut a,
            size,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -120.),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..18 {
            settle(&ctx, &mut a, size);
        }
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Space for upper boxes & crown: 42 in"),
            "{text}"
        );
        assert_eq!(*a.session.project(), before);
    }
}
#[test]
fn all_side_and_part_inspection_share_the_compact_editor_and_return_without_edits() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "cabinet.inspect");
        let text = settle(&ctx, &mut a, size);
        assert!(
            !text.contains("Inspect cabinet")
                && !text.contains("Assembly sequence")
                && !text.contains("Source specification")
        );
        assert!(!a.widget_rects.contains_key("cabinet.inspect"));
        assert!(a.widget_rects.contains_key("cabinet.drawer_sizes"));
        click(&ctx, &mut a, size, "view.Right");
        click(&ctx, &mut a, size, "detail.back");
        assert_eq!(a.destination, sawdraft::ui::Destination::Design);
        assert_eq!(a.cabinet_id, Some(id.clone()));
        click(&ctx, &mut a, size, "destination.Plans");
        let part = a
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == id && p.role == "case-left")
            .or_else(|| {
                a.session
                    .design()
                    .parts
                    .iter()
                    .find(|p| p.cabinet_id == id && p.name.contains("left"))
            })
            .unwrap()
            .clone();
        click(
            &ctx,
            &mut a,
            size,
            &format!("plans.part-select.{}", part.id),
        );
        click(&ctx, &mut a, size, "plans.inspect-part");
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Part reference:") && text.contains("Material: 3/4 plywood"),
            "{text}"
        );
        assert!(!text.contains("Source specification"));
        click(&ctx, &mut a, size, "detail.back");
        assert_eq!(a.destination, sawdraft::ui::Destination::Plans);
        assert_eq!(*a.session.project(), before);
    }
}
#[test]
fn custom_fronts_have_useful_names_and_obvious_removal_without_losing_other_ids() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let fronts = a.session.project().cabinet(&id).unwrap().2.sections[0]
            .fronts
            .clone();
        click(&ctx, &mut a, size, "cabinet.arrangement");
        click(&ctx, &mut a, size, "section.0.width");
        assert!(settle(&ctx, &mut a, size).contains("Column 1"));
        click(&ctx, &mut a, size, "front.0.0.height");
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Drawer 1") && text.contains("Remove front"),
            "{text}"
        );
        click(
            &ctx,
            &mut a,
            size,
            &format!("front.{}.remove", fronts[0].id),
        );
        let c = a.session.project().cabinet(&id).unwrap().2;
        assert_eq!(c.sections[0].fronts.len(), 2);
        assert_eq!(
            c.sections[0]
                .fronts
                .iter()
                .map(|f| &f.id)
                .collect::<Vec<_>>(),
            fronts[1..].iter().map(|f| &f.id).collect::<Vec<_>>()
        );
    }
}
#[test]
fn project_rename_is_available_from_shopping_and_a_single_method_is_not_a_fake_choice() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "cabinet.construction");
        assert!(!a.widget_rects.contains_key("cabinet.profile"));
        assert!(a.widget_rects.contains_key("profile.override"));
        click(&ctx, &mut a, size, "destination.Shopping");
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        edit(&ctx, &mut a, size, "project.name", "Laundry cabinets");
        click(&ctx, &mut a, size, "setup.close");
        assert_eq!(a.session.project().name, "Laundry cabinets");
        assert_eq!(a.destination, sawdraft::ui::Destination::Shopping);
        assert_eq!(a.session.project().rooms, before.rooms);
        assert!(a.session.project().cabinet(&id).is_some());
    }
}

fn with_project(project: Project) -> DesignerApp {
    let mut a = DesignerApp::new(
        project,
        Some(std::env::temp_dir().join(format!("deep-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    a
}

#[test]
fn opening_inspector_sections_reveals_their_first_controls_without_editing_the_project() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let before = a.session.project().clone();
        let front = before.cabinet(&id).unwrap().2.sections[0].fronts[0]
            .id
            .clone();
        for (header, field) in [
            ("cabinet.drawer_sizes", format!("front.{front}.height")),
            ("cabinet.more", "cabinet.offset".into()),
            ("cabinet.construction", "construction.upgrade".into()),
        ] {
            click(&ctx, &mut a, size, header);
            settle(&ctx, &mut a, size);
            let viewport = a.widget_rects["details.viewport"];
            assert!(
                viewport.contains(a.widget_rects[&field].center()),
                "{header} did not reveal {field} at {size:?}"
            );
            assert_eq!(a.session.project(), &before);
            click(&ctx, &mut a, size, header);
        }
    }
}

#[test]
fn selected_objects_only_offer_useful_disclosures_and_retain_recorded_work() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "cabinet.more");
        assert!(!a.widget_rects.contains_key("cabinet.alignment"));
        let original = a.session.project().clone();
        click(&ctx, &mut a, size, "destination.Plans");
        assert!(!a.widget_rects.contains_key("plans.recorded_work"));
        let part = a
            .session
            .design()
            .parts
            .iter()
            .find(|part| part.cabinet_id == id && part.ready && part.role == "case-side")
            .unwrap()
            .id
            .clone();
        a.session.mark_progress(&part, BuildState::Cut).unwrap();
        settle(&ctx, &mut a, size);
        assert!(a.widget_rects.contains_key("plans.recorded_work"));
        click(&ctx, &mut a, size, "plans.recorded_work");
        assert_eq!(a.session.project().rooms, original.rooms);
        assert!(a.session.project().progress.contains_key(&part));

        let mut p = original.clone();
        p.rooms[0].runs[0].cabinets.clear();
        let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper");
        upper.height = l("54");
        let uid = upper.id.clone();
        p.rooms[0].runs[0].cabinets.push(upper);
        let p = sawdraft::planning::stack_upper(&p, &uid, DoorInfill::Wood).unwrap();
        let mut stacked = with_project(p);
        settle(&ctx, &mut stacked, size);
        click(&ctx, &mut stacked, size, &format!("drawing.{uid}"));
        assert!(!stacked.widget_rects.contains_key("cabinet.add_above"));
    }
}

#[test]
fn alignment_only_lists_neighbours_on_the_same_island_face() {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Island", RunKind::Island);
    let mut front = Cabinet::preset(CabinetKind::Base, "Front cabinet");
    front.id = "front".into();
    front.width = l("30");
    let mut back = Cabinet::preset(CabinetKind::Base, "Back cabinet");
    back.row = 1;
    back.id = "back".into();
    back.width = l("30");
    run.cabinets = vec![front, back];
    p.rooms[0].runs = vec![run];
    let mut a = with_project(p.clone());
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.front");
    click(&ctx, &mut a, size, "cabinet.more");
    assert!(!a.widget_rects.contains_key("cabinet.alignment"));
    let mut neighbour = Cabinet::preset(CabinetKind::Upper, "Front upper");
    neighbour.id = "front-upper".into();
    p.rooms[0].runs[0].cabinets.push(neighbour);
    let mut a = with_project(p);
    let ctx = egui::Context::default();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.front");
    click(&ctx, &mut a, size, "cabinet.more");
    click(&ctx, &mut a, size, "cabinet.alignment");
    click(&ctx, &mut a, size, "layout.alignment.target");
    assert!(
        a.widget_rects
            .contains_key("layout.alignment.target.front-upper")
    );
    assert!(!a.widget_rects.contains_key("layout.alignment.target.back"));
}
#[test]
fn alignment_and_clearance_references_show_names_and_navigation_preserves_records() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut first = app();
    let id = add_drawers(&ctx, &mut first, size);
    let mut p = first.session.project().clone();
    let mut neighbor = Cabinet::preset(CabinetKind::Base, "Pantry base");
    neighbor.id = "internal-reference-123".into();
    neighbor.offset = l("60");
    neighbor.width = l("30");
    p.rooms[0].runs[0].cabinets.push(neighbor);
    p.operating_clearances.push(OperatingClearance {
        id: "clearance-test".into(),
        cabinet_id: id.clone(),
        side: ClearanceSide::Left,
        adjacent_object_id: Some("internal-reference-123".into()),
        reserved_width: Length::ZERO,
        required_gap: Length::ZERO,
        opening_degrees: None,
        pull_projection: Length::ZERO,
        source: String::new(),
        applicability: String::new(),
        site_condition: String::new(),
        verified_input_basis: None,
    });
    let mut a = with_project(p);
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, &format!("drawing.{id}"));
    click(&ctx, &mut a, size, "cabinet.more");
    click(&ctx, &mut a, size, "cabinet.alignment");
    click(&ctx, &mut a, size, "layout.alignment.target");
    click(
        &ctx,
        &mut a,
        size,
        "layout.alignment.target.internal-reference-123",
    );
    let text = settle(&ctx, &mut a, size);
    assert!(
        text.contains("Pantry base") && !text.contains("internal-reference-123"),
        "{text}"
    );
    click(&ctx, &mut a, size, "cabinet.clearances");
    let text = settle(&ctx, &mut a, size);
    assert!(!text.contains("internal-reference-123"), "{text}");
    assert_eq!(*a.session.project(), before);
}
#[test]
fn sink_installation_records_remain_reachable_without_a_second_size_editor() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let mut p = app().session.project().clone();
        let mut sink = Cabinet::preset(CabinetKind::Sink, "Kitchen sink");
        sink.id = "sink".into();
        sink.width = l("36");
        let mut basin = defaults::example_sink(l("30"), l("20"));
        basin.support = Some(SinkSupport {
            material_id: "ply34".into(),
            width: l("3"),
            thickness: l("3/4"),
            elevation: l("24"),
            verified: false,
            notes: "Check maker's support instructions".into(),
        });
        sink.sinks.push(basin);
        p.rooms[0].runs[0].cabinets.push(sink);
        let ctx = egui::Context::default();
        let mut a = with_project(p);
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.sink");
        click(&ctx, &mut a, size, "cabinet.sink_installation");
        click(&ctx, &mut a, size, "sink.0.support.width");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("3/4 plywood"), "{text}");
        assert!(!text.contains("Source specification"));
        assert_eq!(*a.session.project(), before);
    }
}

#[test]
fn each_sink_confirmation_checkbox_dispatches_its_own_true_request() {
    let size = Vec2::new(1600., 1000.);
    let ctx = egui::Context::default();
    let mut p = app().session.project().clone();
    let mut cabinet = Cabinet::preset(CabinetKind::Sink, "Kitchen sink");
    cabinet.id = "sink-base".into();
    cabinet.width = l("36");
    let mut basin = defaults::example_sink(l("30"), l("20"));
    basin.id = "sink".into();
    basin.mount = SinkMount::Apron;
    basin.installation_verified = false;
    basin.apron = Some(ApronSpec {
        opening_width: l("30"),
        opening_height: l("9"),
        remove_front_stretcher: false,
        verified: false,
    });
    basin.support = Some(SinkSupport {
        material_id: "ply34".into(),
        width: l("3"),
        thickness: l("3/4"),
        elevation: l("24"),
        verified: false,
        notes: "Review product support instructions".into(),
    });
    cabinet.sinks.push(basin);
    p.rooms[0].runs[0].cabinets.push(cabinet);
    let mut a = with_project(p);
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.sink-base");
    click(&ctx, &mut a, size, "cabinet.sink_installation");

    for (key, is_verified) in [
        ("sink.sink.check.Installation", 0),
        ("sink.sink.check.Apron", 1),
        ("sink.sink.check.Support", 2),
    ] {
        click(&ctx, &mut a, size, key);
        let approved = &a.session.project().cabinet("sink-base").unwrap().2.sinks[0];
        match is_verified {
            0 => {
                assert!(approved.installation_verified);
                assert!(!approved.apron.as_ref().unwrap().verified);
                assert!(!approved.support.as_ref().unwrap().verified);
            }
            1 => {
                assert!(approved.installation_verified);
                assert!(approved.apron.as_ref().unwrap().verified);
                assert!(!approved.support.as_ref().unwrap().verified);
            }
            _ => {
                assert!(approved.installation_verified);
                assert!(approved.apron.as_ref().unwrap().verified);
                assert!(approved.support.as_ref().unwrap().verified);
            }
        }
    }

    click(&ctx, &mut a, size, "sink.sink.check.Installation");
    let withdrawn = &a.session.project().cabinet("sink-base").unwrap().2.sinks[0];
    assert!(!withdrawn.installation_verified);
    assert!(withdrawn.apron.as_ref().unwrap().verified);
    assert!(withdrawn.support.as_ref().unwrap().verified);

    click(&ctx, &mut a, size, "sink.sink.check.Apron");
    let withdrawn = &a.session.project().cabinet("sink-base").unwrap().2.sinks[0];
    assert!(!withdrawn.installation_verified);
    assert!(!withdrawn.apron.as_ref().unwrap().verified);
    assert!(withdrawn.support.as_ref().unwrap().verified);

    click(&ctx, &mut a, size, "sink.sink.check.Support");
    let withdrawn = &a.session.project().cabinet("sink-base").unwrap().2.sinks[0];
    assert!(!withdrawn.installation_verified);
    assert!(!withdrawn.apron.as_ref().unwrap().verified);
    assert!(!withdrawn.support.as_ref().unwrap().verified);
}
#[test]
fn returning_from_an_island_back_face_shows_the_straight_wall_front() {
    let size = Vec2::new(1000., 700.);
    let mut p = app().session.project().clone();
    let mut island = Run::new("Island", RunKind::Island);
    island.id = "island".into();
    p.rooms[0].runs.push(island);
    let ctx = egui::Context::default();
    let mut a = with_project(p);
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.run");
    click(&ctx, &mut a, size, "run.island");
    click(&ctx, &mut a, size, "layout.fit_details");
    click(&ctx, &mut a, size, "layout.row.1");
    assert!(
        a.widget_rects
            .keys()
            .any(|k| k.starts_with("drawing.gap:island:1:"))
    );
    click(&ctx, &mut a, size, "design.run");
    click(&ctx, &mut a, size, "run.wall");
    assert!(
        a.widget_rects
            .keys()
            .any(|k| k.starts_with("drawing.gap:wall:0:"))
    );
    assert!(
        !a.widget_rects
            .keys()
            .any(|k| k.starts_with("drawing.gap:wall:1:"))
    );
    assert_eq!(*a.session.project(), before);
}

#[test]
fn saved_base_with_sinks_keeps_measured_controls_and_deliberate_size_preview() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let mut p = app().session.project().clone();
        let mut cabinet = Cabinet::preset(CabinetKind::Base, "Saved sink base");
        cabinet.id = "saved-sink-base".into();
        cabinet.width = l("36");
        cabinet.depth = l("24");
        let mut sink = defaults::example_sink(l("40"), l("48"));
        sink.center_x = l("18");
        sink.depth = l("32");
        sink.bowl_front_back = Some(l("30"));
        sink.center_y = l("12");
        cabinet.sinks.push(sink);
        p.rooms[0].runs[0].cabinets.push(cabinet);
        let ctx = egui::Context::default();
        let mut a = with_project(p);
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.saved-sink-base");
        assert!(a.widget_rects.contains_key("cabinet.sink.add"));
        assert!(a.widget_rects.contains_key("cabinet.sink.0.width"));
        click(&ctx, &mut a, size, "sink.propose");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Review proposed change"), "{text}");
        // Depth: 3/4 setback + 1/4 back + 30 bowl + two 1/2 clearances + 3/4 frame.
        assert!(text.contains("48 in x 34 1/2 in x 32 3/4 in"), "{text}");
        assert!(
            text.contains("24 in from left / 16 1/2 in from rear"),
            "{text}"
        );
        assert_eq!(*a.session.project(), before);
        // Existing collision/readiness checks still apply: sizing is never approval to build.
        click(&ctx, &mut a, size, "preview.cancel");
        assert_eq!(*a.session.project(), before);
        click(&ctx, &mut a, size, "sink.propose");
        a.session.record_handoff().unwrap();
        let accepted = a.session.project().clone();
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("This review is out of date"), "{text}");
        click(&ctx, &mut a, size, "preview.cancel");
        assert_eq!(a.session.project(), &accepted);
    }
}

#[test]
fn measured_sink_edits_and_deliberate_rechecking_use_shared_verification() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let mut p = app().session.project().clone();
        let mut c = Cabinet::preset(CabinetKind::Base, "Saved sink base");
        c.id = "base".into();
        c.width = l("36");
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        let mut s = defaults::example_sink(l("16"), l("24"));
        s.id = "checked-sink".into();
        s.mount = SinkMount::DropIn;
        s.center_x = l("18");
        s.bowl_front_back = Some(l("8"));
        s.source = "Manufacturer instructions".into();
        s.installation_verified = true;
        c.sinks.push(s);
        p.rooms[0].runs[0].cabinets.push(c);
        let ctx = egui::Context::default();
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.base");
        click(&ctx, &mut a, size, "cabinet.sink_installation");
        edit(&ctx, &mut a, size, "sink.0.drop", "8");
        let s = &a.session.project().cabinet("base").unwrap().2.sinks[0];
        assert_eq!(s.bowl_depth, Some(l("8")));
        assert!(!s.installation_verified);
        let before = s.clone();
        click(&ctx, &mut a, size, "sink.checked-sink.check.Installation");
        let s = &a.session.project().cabinet("base").unwrap().2.sinks[0];
        assert!(s.installation_verified);
        assert_eq!(s.source, before.source);
        assert_eq!(s.plumbing, before.plumbing);
    }
}

#[test]
fn replacing_session_with_matching_file_revision_refreshes_shopping_reports() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1600., 1000.);
    let mut a = app();
    add_drawers(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "destination.Shopping");
    settle(&ctx, &mut a, size);
    let mut replacement = a.session.project().clone();
    replacement
        .materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .name = "Birch replacement sheets".into();
    let revision = replacement.revision;
    a.session = sawdraft::application::Session::new(replacement);
    assert_eq!(a.session.project().revision, revision);
    let text = settle(&ctx, &mut a, size);
    assert!(text.contains("Birch replacement sheets"), "{text}");
}

#[test]
fn approved_recipe_upgrade_is_explicit_cancellable_and_undoable_at_both_sizes() {
    for size in [egui::vec2(1600., 1000.), egui::vec2(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut p = defaults::legacy_project();
        let mut run = Run::new("Legacy wall", RunKind::Wall);
        run.id = "wall".into();
        let c = Cabinet::preset(CabinetKind::Base, "Legacy base");
        let id = c.id.clone();
        run.cabinets.push(c);
        p.rooms[0].runs = vec![run];
        let mut a = DesignerApp::new(
            p,
            Some(std::env::temp_dir().join(format!("recipe-ui-{}.json", uuid::Uuid::new_v4()))),
        );
        a.session.path = None;
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, &format!("drawing.{id}"));
        click(&ctx, &mut a, size, "cabinet.construction");
        let original = a.session.project().clone();
        click(&ctx, &mut a, size, "construction.upgrade");
        assert_eq!(a.session.project(), &original);
        assert!(a.widget_rects.contains_key("preview.apply"));
        click(&ctx, &mut a, size, "preview.cancel");
        assert_eq!(a.session.project(), &original);
        click(&ctx, &mut a, size, "construction.upgrade");
        click(&ctx, &mut a, size, "preview.apply");
        let c = a.session.project().cabinet(&id).unwrap().2;
        assert_eq!(
            a.session.project().profile(c).unwrap().recipe,
            ConstructionRecipe::Diy2026
        );
        assert_eq!(
            a.session.project().hardware_item(&c.slide_id).unwrap().sku,
            "563F5330B"
        );
        assert!(a.session.undo());
        assert_eq!(
            a.session
                .project()
                .profile(a.session.project().cabinet(&id).unwrap().2)
                .unwrap()
                .recipe,
            ConstructionRecipe::Legacy
        );
        assert!(a.session.redo());
        assert_eq!(
            a.session
                .project()
                .profile(a.session.project().cabinet(&id).unwrap().2)
                .unwrap()
                .recipe,
            ConstructionRecipe::Diy2026
        );
    }
}

#[test]
fn new_drawer_can_select_side_mount_and_return_to_default_without_undermount_operations() {
    let size = egui::vec2(1600., 1000.);
    let ctx = egui::Context::default();
    let mut p = defaults::empty_project();
    let mut r = Run::new("New wall", RunKind::Wall);
    r.id = "wall".into();
    let c = Cabinet::preset(CabinetKind::Base, "New drawers");
    let id = c.id.clone();
    let front = c.sections[0].fronts[0].id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    let mut a = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("slide-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, &format!("drawing.{id}"));
    click(&ctx, &mut a, size, "cabinet.drawer_sizes");
    click(&ctx, &mut a, size, &format!("cabinet.drawer.{front}"));
    click(&ctx, &mut a, size, "drawer.slide");
    click(
        &ctx,
        &mut a,
        size,
        &format!("drawer.slide.option.{}", sawdraft::construction::SIDE_MOUNT),
    );
    let c = a.session.project().cabinet(&id).unwrap().2;
    assert_eq!(
        c.sections[0].fronts[0].slide_id.as_deref(),
        Some(sawdraft::construction::SIDE_MOUNT)
    );
    let o = a
        .session
        .design()
        .openings
        .iter()
        .find(|o| o.front_id == front)
        .unwrap();
    assert_eq!(o.drawer_outside_width, Some(l("31 7/16")));
    assert!(
        !a.session
            .design()
            .parts
            .iter()
            .filter(|p| p.id.contains(&front) && p.role.starts_with("drawer-"))
            .flat_map(|p| &p.machining)
            .any(|m| matches!(m.kind.as_str(), "notch" | "bore" | "template"))
    );
    click(&ctx, &mut a, size, "drawer.slide");
    click(&ctx, &mut a, size, "drawer.slide.inherit");
    assert_eq!(
        a.session.project().cabinet(&id).unwrap().2.sections[0].fronts[0].slide_id,
        None
    );
}

#[test]
fn room_navigation_exposes_multiple_walls_and_an_island_without_changing_source() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let room_id = a.session.project().rooms[0].id.clone();
        let original_wall = a.session.project().rooms[0].runs[0].clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "space.add_wall_direct");
        click(&ctx, &mut a, size, "space.add_wall_direct");
        click(&ctx, &mut a, size, "space.add_options");
        click(&ctx, &mut a, size, "space.add_island_direct");
        let room = &a.session.project().rooms[0];
        assert_eq!(room.runs.len(), 4);
        assert_eq!(room.runs[0], original_wall);
        assert_eq!(room.runs[1].name, "Wall 1");
        assert_eq!(room.runs[2].name, "Wall 2");
        assert_eq!(room.runs[3].name, "Island 1");
        assert_eq!(room.runs[3].kind, RunKind::Island);
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Island length") && text.contains("Island settings"));
        edit(&ctx, &mut a, size, "run.name", "Work island");
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "design.room");
        assert!(settle(&ctx, &mut a, size).contains("3 walls · 1 island"));
        click(&ctx, &mut a, size, &format!("room.{room_id}"));
        click(&ctx, &mut a, size, "setup.room");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Room settings"), "size={size:?}: {text}");
        let island_id = a.session.project().rooms[0].runs[3].id.clone();
        assert!(
            a.widget_rects
                .contains_key(&format!("room.area.{island_id}"))
        );
        click(&ctx, &mut a, size, "room.area.wall");
        assert_eq!(a.run_id, "wall");
        assert_eq!(a.room_id, room_id);
        assert_eq!(a.session.project(), &before);
        let reopened =
            sawdraft::persistence::parse_project(&serde_json::to_string(&before).unwrap()).unwrap();
        assert_eq!(reopened, before);
    }
}

#[test]
fn an_empty_room_can_add_its_first_wall_and_room_switching_keeps_areas_in_their_room() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let first_room = a.session.project().rooms[0].clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.room");
    click(&ctx, &mut a, size, "space.add_room");
    edit(&ctx, &mut a, size, "room.name", "Library");
    assert!(settle(&ctx, &mut a, size).contains("Use + Wall (or its Island option)"));
    click(&ctx, &mut a, size, "room.add_wall");
    let library_id = a.room_id.clone();
    assert_eq!(a.session.project().rooms[0], first_room);
    assert_eq!(a.session.project().rooms[1].runs[0].name, "Wall 1");
    let library_wall = a.run_id.clone();
    let before = a.session.project().clone();
    click(&ctx, &mut a, size, "design.room");
    click(&ctx, &mut a, size, &format!("room.{}", first_room.id));
    assert_eq!(a.run_id, "wall");
    click(&ctx, &mut a, size, "design.room");
    click(&ctx, &mut a, size, &format!("room.{library_id}"));
    assert_eq!(a.run_id, library_wall);
    click(&ctx, &mut a, size, "destination.Shopping");
    click(&ctx, &mut a, size, "scope.selector");
    click(&ctx, &mut a, size, &format!("target.room.{library_id}"));
    let text = settle(&ctx, &mut a, size);
    assert!(text.contains("Library") && text.contains("Room"));
    assert_eq!(a.session.project(), &before);
}

#[test]
fn long_area_names_keep_room_navigation_and_creation_actions_on_one_row() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "space.menu");
    click(&ctx, &mut a, size, "space.run_details");
    edit(
        &ctx,
        &mut a,
        size,
        "run.name",
        "Range wall with a deliberately long descriptive name",
    );
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    let y = a.widget_rects["design.room"].center().y;
    for key in [
        "design.run",
        "space.add_wall_direct",
        "space.add_options",
        "setup.room",
    ] {
        assert!(
            (a.widget_rects[key].center().y - y).abs() < 3.,
            "{key} wrapped below room navigation"
        );
    }
    assert_eq!(a.session.project(), &before);
}

#[test]
fn project_menu_shows_current_file_folder_and_save_as_without_changing_the_design() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let path = std::env::temp_dir().join(format!(
            "sawdraft-location-{}.cabinet.json",
            uuid::Uuid::new_v4()
        ));
        a.session.save_as(&path).unwrap();
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains(path.file_name().unwrap().to_str().unwrap()));
        let folder = path.parent().unwrap();
        let folder_name = folder.file_name().unwrap_or(folder.as_os_str());
        assert!(text.contains(&format!("In {}", folder_name.to_string_lossy())));
        assert!(text.contains("Save As") && text.contains("Copy file location"));
        assert_eq!(a.session.project(), &before);
        assert!(a.widget_rects["file.menu"].right() <= size.x);
        std::fs::remove_file(path).unwrap();
    }
}
#[test]
fn keyboard_save_submits_the_current_measurement_before_writing_the_file() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let path = std::env::temp_dir().join(format!("sawdraft-keysave-{}.json", uuid::Uuid::new_v4()));
    a.session.save_as(&path).unwrap();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.run_length");
    let command = Modifiers {
        command: true,
        ctrl: true,
        ..Modifiers::NONE
    };
    frame(
        &ctx,
        &mut a,
        size,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: command,
            },
            Event::Text("108".into()),
        ],
    );
    assert_eq!(a.session.project().rooms[0].runs[0].length, l("120"));
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: command,
        }],
    );
    settle(&ctx, &mut a, size);
    assert_eq!(
        sawdraft::persistence::load_project(&path).unwrap().rooms[0].runs[0].length,
        l("108")
    );
    assert!(!a.session.dirty);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn explicit_legacy_discard_retires_recovery_and_normal_open_does_not_prompt() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let p = defaults::empty_project();
    let path = std::env::temp_dir().join(format!("sawdraft-dismiss-{}.json", uuid::Uuid::new_v4()));
    sawdraft::persistence::save_project(&p, &path).unwrap();
    let mut recovered = p.clone();
    recovered.name = "Recovered changes".into();
    sawdraft::persistence::save_recovery(&recovered, &path).unwrap();
    let mut a = DesignerApp::new(p.clone(), Some(path.clone()));
    settle(&ctx, &mut a, size);
    assert!(!a.widget_rects.contains_key("recovery.ignore"));
    assert_eq!(a.session.discover_recovery().unwrap(), Some(recovered));
    a.session.discard_recovery().unwrap();
    assert!(!sawdraft::persistence::recovery_path(&path).exists());
    assert_eq!(a.session.project(), &p);
    drop(a);
    let mut reopened = DesignerApp::new(p.clone(), Some(path.clone()));
    settle(&ctx, &mut reopened, size);
    assert!(!reopened.widget_rects.contains_key("recovery.restore"));
    std::fs::remove_file(path).unwrap();
}
#[test]
fn named_new_preserves_outgoing_legacy_recovery_without_opening_it() {
    if creation_support::isolated("named_new_preserves_outgoing_legacy_recovery_without_opening_it")
    {
        return;
    }
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    a.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
    let path = std::env::temp_dir().join(format!("sawdraft-new-{}.json", uuid::Uuid::new_v4()));
    a.session.save_as(&path).unwrap();
    settle(&ctx, &mut a, size);
    edit(&ctx, &mut a, size, "design.run_length", "108");
    let checkpoint = a.session.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "new");
    wait_new_form(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "new.cancel");
    assert!(sawdraft::persistence::recovery_path(&path).exists());
    assert_eq!(
        sawdraft::persistence::load_project(&path).unwrap(),
        *a.session.project()
    );
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "new");
    let destination = creation_support::Scratch::new();
    create_named(&ctx, &mut a, size, &destination.0);
    assert!(!a.widget_rects.contains_key("recovery.restore"));
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
    assert_eq!(
        a.session.path.as_ref(),
        Some(&destination.file("New design.cabinet"))
    );
    assert!(a.session.project().rooms[0].runs.is_empty());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(checkpoint).unwrap();
}
#[test]
fn rejected_input_cannot_silently_pass_save_and_continue() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let path = std::env::temp_dir().join(format!("sawdraft-draft-{}.json", uuid::Uuid::new_v4()));
    a.session.save_as(&path).unwrap();
    settle(&ctx, &mut a, size);
    edit(&ctx, &mut a, size, "design.run_length", "invalid");
    let before = a.session.project().clone();
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "new");
    assert!(a.widget_rects.contains_key("transition.fix_input"));
    click(&ctx, &mut a, size, "transition.fix_input");
    assert_eq!(a.session.project(), &before);
    assert_eq!(sawdraft::persistence::load_project(&path).unwrap(), before);
    assert!(a.widget_rects.contains_key("transition.cancel"));
    assert!(!a.widget_rects.contains_key("new.create"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn normal_open_preserves_primary_and_legacy_copy_without_choices_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut original = app();
        let path = std::env::temp_dir().join(format!(
            "sawdraft-recovery-explanation-{}.json",
            uuid::Uuid::new_v4()
        ));
        original.session.save_as(&path).unwrap();
        let saved = original.session.project().clone();
        let mut copy = saved.clone();
        copy.rooms[0].runs[0].length = l("108");
        sawdraft::persistence::save_recovery(&copy, &path).unwrap();
        let checkpoint = sawdraft::persistence::recovery_path(&path);
        let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
        let primary_bytes = std::fs::read(&path).unwrap();
        // Reopening follows closing the original editing window.
        drop(original);
        let mut a = DesignerApp::new(saved.clone(), Some(path.clone()));
        let text = settle(&ctx, &mut a, size);
        assert!(!text.contains("Why this appeared") && !text.contains("30 seconds"));
        assert!(!text.contains("Automatic copy found"));
        for key in ["recovery.restore", "recovery.ignore", "recovery.later"] {
            assert!(!a.widget_rects.contains_key(key));
        }
        assert_eq!(a.session.project(), &saved);
        assert_eq!(sawdraft::persistence::load_project(&path).unwrap(), saved);
        assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
        assert_eq!(std::fs::read(&path).unwrap(), primary_bytes);
        assert_eq!(a.session.project(), &saved);
        std::fs::remove_file(sawdraft::persistence::recovery_path(&path)).unwrap();
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn novice_measures_room_fills_wall_and_keeps_correct_names() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = DesignerApp::new(
            defaults::empty_project(),
            Some(std::env::temp_dir().join(format!("novice-{}.json", uuid::Uuid::new_v4()))),
        );
        a.session.path = None;
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "setup.room");
        assert!(a.widget_rects["details.viewport"].contains_rect(a.widget_rects["room.ceiling"]));
        edit(&ctx, &mut a, size, "room.width", "10 ft");
        click(&ctx, &mut a, size, "space.add_wall_direct");
        let run = &a.session.project().rooms[0].runs[0];
        assert_eq!(run.x, Length::ZERO);
        assert_eq!(run.length, l("120"));
        let id = add_drawers(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "cabinet.fronts");
        click(&ctx, &mut a, size, "cabinet.fronts.1");
        assert_eq!(
            a.session.project().cabinet(&id).unwrap().2.name,
            "Drawer above doors"
        );
        click(&ctx, &mut a, size, "cabinet.duplicate");
        click(&ctx, &mut a, size, "cabinet.duplicate");
        assert_eq!(
            a.session.project().rooms[0].runs[0].cabinets[2].name,
            "Drawer above doors · 3"
        );
        click(&ctx, &mut a, size, "design.add");
        assert!(a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
        click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
        click(&ctx, &mut a, size, "insert.add");
        let cabinets = &a.session.project().rooms[0].runs[0].cabinets;
        assert_eq!(cabinets.len(), 4);
        assert_eq!(cabinets[3].width, l("29 1/2"));
        assert!(
            !a.session
                .design()
                .issues
                .iter()
                .any(|i| i.field == "placement")
        );
    }
}

#[test]
fn local_wall_fit_ignores_placeholder_room_position_without_any_repair() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut p = defaults::empty_project();
    p.rooms[0].width = l("120");
    let mut run = Run::new("Existing wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("120");
    p.rooms[0].runs.push(run);
    let mut a = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("local-fit-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.add");
    click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
    edit(&ctx, &mut a, size, "insert.width", "119 1/2");
    click(&ctx, &mut a, size, "insert.add");
    let r = &a.session.project().rooms[0].runs[0];
    assert_eq!(r.cabinets.len(), 1);
    assert_eq!(r.x, l("12"));
    assert!(!a.widget_rects.contains_key("insert.room_position"));
    assert!(
        !a.session
            .design()
            .issues
            .iter()
            .any(|i| i.field == "placement")
    );
}

fn upper_app() -> DesignerApp {
    let mut a = app();
    let mut p = a.session.project().clone();
    let r = &mut p.rooms[0].runs[0];
    let mut base = Cabinet::preset(CabinetKind::Base, "Base cabinet");
    base.id = "base".into();
    base.width = l("36");
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper cabinet");
    upper.id = "upper".into();
    upper.width = l("30");
    upper.mount_height = l("54");
    upper.height = l("54");
    upper.sections[0].shelves.push(Shelf {
        id: "upper-shelf".into(),
        kind: ShelfKind::Adjustable,
        elevation: l("18"),
        depth: l("10"),
    });
    r.cabinets = vec![base, upper];
    a.session = sawdraft::application::Session::new(p);
    a
}

#[test]
fn quick_upper_drag_captures_press_origin_and_is_undoable_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        let before = a.session.project().clone();
        let rect = a.widget_rects["drawing.upper"];
        let start = rect.center();
        let end = start + Vec2::new(rect.width(), 0.);
        frame(
            &ctx,
            &mut a,
            size,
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
        // No intermediate point within the upper: this failed during the exploratory audit.
        frame(&ctx, &mut a, size, vec![Event::PointerMoved(end)]);
        frame(
            &ctx,
            &mut a,
            size,
            vec![Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        settle(&ctx, &mut a, size);
        assert_eq!(
            a.session.project().cabinet("upper").unwrap().2.offset,
            l("30")
        );
        click(&ctx, &mut a, size, "undo");
        let mut restored = a.session.project().clone();
        restored.revision = before.revision;
        assert_eq!(restored, before);
    }
}
#[test]
fn shopping_summaries_scroll_and_review_price_field_is_visible_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "destination.Shopping");
        assert!(a.widget_rects["shopping.viewport"].height() > size.y * 0.65);
        click(&ctx, &mut a, size, "shopping.review");
        let key = a
            .widget_rects
            .keys()
            .find(|k| k.starts_with("shopping.review.price."))
            .unwrap()
            .clone();
        click(&ctx, &mut a, size, &key);
        for _ in 0..30 {
            frame(&ctx, &mut a, size, vec![]);
        }
        let visible = a
            .widget_rects
            .iter()
            .filter(|(k, r)| {
                k.starts_with("shopping.price.")
                    && a.widget_rects["shopping.viewport"].contains_rect(**r)
            })
            .count();
        assert!(
            visible > 0,
            "A review action must reveal an editable price inside the viewport: {:?}",
            a.widget_rects
                .iter()
                .filter(
                    |(k, _)| k.starts_with("shopping.price.") || k.as_str() == "shopping.viewport"
                )
                .collect::<Vec<_>>()
        );
        assert_eq!(a.session.project(), &before);
    }
}
#[test]
fn excluded_shelf_leads_to_its_own_support_product_without_design_changes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        let part = a
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.role == "shelf" && !p.ready)
            .unwrap()
            .clone();
        click(&ctx, &mut a, size, "destination.Plans");
        click(&ctx, &mut a, size, "workshop.tab.cutting");
        click(&ctx, &mut a, size, "cutting.tab.unreleased");
        for _ in 0..12 {
            if a.widget_rects
                .contains_key(&format!("cutting.excluded.{}", part.id))
            {
                break;
            }
            click(&ctx, &mut a, size, "cutting.page.next");
        }
        click(&ctx, &mut a, size, &format!("cutting.excluded.{}", part.id));
        let before = a.session.project().clone();
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Select a verified shelf-pin") && !text.contains("Dishwasher needs"),
            "{text}"
        );
        click(&ctx, &mut a, size, "part.shelf_supports");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Shelf-support product & drilling"));
        assert!(a.widget_rects.keys().any(|k| k.starts_with("pin.")));
        click(&ctx, &mut a, size, "setup.close");
        click(&ctx, &mut a, size, "destination.Design");
        assert_eq!(a.selected, "upper");
        assert!(a.widget_rects.contains_key("cabinet.width"));
        assert_eq!(a.session.project(), &before);
    }
}

#[test]
fn reserved_space_menu_opens_a_reservation_and_adds_no_cabinet() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "opening.menu");
        click(&ctx, &mut a, size, "opening.add.reserved");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Reserved width"));
        assert!(!a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
        edit(&ctx, &mut a, size, "insert.width", "24");
        click(&ctx, &mut a, size, "insert.add");
        let run = &a.session.project().rooms[0].runs[0];
        assert!(run.cabinets.is_empty());
        assert!(run.appliance_openings[0].reserved_space);
        assert_eq!(run.appliance_openings[0].width, l("24"));
    }
}

#[test]
fn appliance_details_are_not_a_second_basic_editor_and_edit_the_actual_appliance() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut p = defaults::empty_project();
        let mut run = Run::new("Appliance wall", RunKind::Wall);
        run.id = "wall".into();
        let mut o = sawdraft::appliances::preset(ApplianceKind::Dishwasher, &run, 0, l("0"));
        o.id = "dw".into();
        run.appliance_openings.push(o);
        p.rooms[0].runs.push(run);
        let mut a = DesignerApp::new(
            p,
            Some(
                std::env::temp_dir()
                    .join(format!("control-appliance-{}.json", uuid::Uuid::new_v4())),
            ),
        );
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.dw");
        click(&ctx, &mut a, size, "opening.advanced");
        let text = settle(&ctx, &mut a, size);
        assert!(
            !text.contains("Clear opening width"),
            "The advanced panel must not repeat the basic opening editor: {text}"
        );
        assert!(!a.widget_rects.contains_key("layout.opening.mount"));
        edit(&ctx, &mut a, size, "layout.opening.body_width", "23 1/2");
        let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
        assert_eq!(o.body_width, Some(l("23 1/2")));
        assert_eq!(o.width, l("24"));
    }
}

#[test]
fn manual_upper_height_changes_only_the_selected_upper_and_can_return_to_auto() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let a = upper_app();
        let mut p = a.session.project().clone();
        let mut other = p.cabinet("upper").unwrap().2.clone();
        other.id = "other-upper".into();
        other.offset = l("36");
        for s in &mut other.sections {
            s.id = new_id("section");
            for f in &mut s.fronts {
                f.id = new_id("front");
            }
            for sh in &mut s.shelves {
                sh.id = new_id("shelf");
            }
        }
        p.rooms[0].runs[0].cabinets.push(other);
        let mut a = DesignerApp::new(
            p,
            Some(std::env::temp_dir().join(format!("control-upper-{}.json", uuid::Uuid::new_v4()))),
        );
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        click(&ctx, &mut a, size, "cabinet.manual_height");
        assert!(a.session.project().rooms[0].runs[0].auto_upper_height);
        edit(&ctx, &mut a, size, "cabinet.height", "42");
        assert_eq!(
            a.session.project().cabinet("upper").unwrap().2.height,
            l("42")
        );
        assert_eq!(
            a.session.project().cabinet("other-upper").unwrap().2.height,
            l("54")
        );
        assert!(
            !a.session
                .project()
                .cabinet("other-upper")
                .unwrap()
                .2
                .height_locked
        );
        click(&ctx, &mut a, size, "cabinet.auto_height");
        assert_eq!(
            a.session.project().cabinet("upper").unwrap().2.height,
            l("54")
        );
    }
}

#[test]
fn plumbing_reservations_can_be_removed_and_restored_without_removing_the_sink() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.add");
    click(&ctx, &mut a, size, "insert.choice.Sink");
    click(&ctx, &mut a, size, "insert.add");
    let id = a.cabinet_id.clone().unwrap();
    click(&ctx, &mut a, size, "cabinet.sink_installation");
    click(&ctx, &mut a, size, "sink.0.plumbing");
    let before = a.session.project().clone();
    assert_eq!(
        before.cabinet(&id).unwrap().2.sinks[0].plumbing.len(),
        1,
        "{}",
        settle(&ctx, &mut a, size)
    );
    let sink_id = before.cabinet(&id).unwrap().2.sinks[0].id.clone();
    click(&ctx, &mut a, size, "sink.0.zone.0.open");
    click(&ctx, &mut a, size, "sink.0.zone.0.remove");
    let sink = &a.session.project().cabinet(&id).unwrap().2.sinks[0];
    assert_eq!(sink.id, sink_id);
    assert!(sink.plumbing.is_empty());
    click(&ctx, &mut a, size, "undo");
    let mut restored = a.session.project().clone();
    restored.revision = before.revision;
    assert_eq!(restored, before);
}

#[test]
fn drawer_part_buttons_open_part_inspection_and_return_to_the_cabinet() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let id = add_drawers(&ctx, &mut a, size);
    let front = a.session.project().cabinet(&id).unwrap().2.sections[0].fronts[0]
        .id
        .clone();
    click(&ctx, &mut a, size, "cabinet.drawer_sizes");
    click(&ctx, &mut a, size, &format!("cabinet.drawer.{front}"));
    let before = a.session.project().clone();
    let part = a
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == id && p.id.contains(&front))
        .unwrap()
        .id
        .clone();
    click(&ctx, &mut a, size, &format!("drawer.part.{part}"));
    assert!(settle(&ctx, &mut a, size).contains("Part reference:"));
    assert_eq!(a.workspace, sawdraft::ui::Workspace::Cabinet);
    click(&ctx, &mut a, size, "detail.back");
    assert_eq!(a.selected, id);
    assert_eq!(a.session.project(), &before);
}

#[test]
fn customize_button_disappears_once_customized_and_hardware_follows_front_type() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let id = add_drawers(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "cabinet.construction");
    assert!(a.widget_rects.contains_key("cabinet.pull"));
    assert!(!a.widget_rects.contains_key("cabinet.shelf_pin"));
    click(&ctx, &mut a, size, "profile.override");
    assert!(
        a.session
            .project()
            .cabinet(&id)
            .unwrap()
            .2
            .profile_override
            .is_some()
    );
    assert!(!a.widget_rects.contains_key("profile.override"));
    assert!(a.widget_rects.contains_key("profile.reset"));
    click(&ctx, &mut a, size, "profile.reset");
    assert!(
        a.session
            .project()
            .cabinet(&id)
            .unwrap()
            .2
            .profile_override
            .is_none()
    );
}

#[test]
fn history_buttons_reflect_available_design_history() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    settle(&ctx, &mut a, size);
    let before = a.session.project().clone();
    assert!(!a.session.can_undo());
    assert!(!a.session.can_redo());
    click(&ctx, &mut a, size, "undo");
    click(&ctx, &mut a, size, "redo");
    assert_eq!(a.session.project(), &before);
    add_drawers(&ctx, &mut a, size);
    assert!(a.session.can_undo());
    assert!(!a.session.can_redo());
    click(&ctx, &mut a, size, "undo");
    assert!(a.session.can_redo());
    click(&ctx, &mut a, size, "redo");
    assert!(!a.session.can_redo());
}

#[test]
fn countertop_dialog_blocks_background_undo_and_preserves_cabinet_height() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let id = add_drawers(&ctx, &mut a, size);
    let before = a.session.project().clone();
    click(&ctx, &mut a, size, "space.menu");
    click(&ctx, &mut a, size, "design.countertop");
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        }],
    );
    assert_eq!(a.session.project(), &before);
    edit(&ctx, &mut a, size, "countertop.thickness", "2");
    click(&ctx, &mut a, size, "countertop.close");
    assert_eq!(
        a.session.project().cabinet(&id).unwrap().2.height,
        before.cabinet(&id).unwrap().2.height
    );
    assert_eq!(
        a.session.project().rooms[0].runs[0].external_top_thickness,
        l("2")
    );
}

#[test]
fn undo_while_typing_is_text_undo_and_does_not_remove_the_cabinet() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = app();
    let id = add_drawers(&ctx, &mut a, size);
    let before = a.session.project().clone();
    click(&ctx, &mut a, size, "cabinet.width");
    frame(&ctx, &mut a, size, vec![Event::Text("1".into())]);
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        }],
    );
    assert!(a.session.project().cabinet(&id).is_some());
    assert_eq!(a.session.project(), &before);
}

#[test]
fn opening_clearance_can_be_removed_and_undo_restores_its_exact_record() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    add_drawers(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "cabinet.more");
    click(&ctx, &mut a, size, "cabinet.clearances");
    click(&ctx, &mut a, size, "clearance.Left.add");
    let before = a.session.project().clone();
    assert_eq!(before.operating_clearances.len(), 1);
    click(&ctx, &mut a, size, "clearance.Left.remove");
    assert!(a.session.project().operating_clearances.is_empty());
    click(&ctx, &mut a, size, "undo");
    let mut restored = a.session.project().clone();
    restored.revision = before.revision;
    assert_eq!(restored, before);
}

#[test]
fn bookcase_source_commits_on_enter_and_unavailable_base_does_not_change_placement() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut p = app().session.project().clone();
        p.rooms[0].ceiling = l("96");
        let (next, id) = sawdraft::bookcase::add(&p, "wall", 0, l("0"), l("30"), None).unwrap();
        p = next;
        let ctx = egui::Context::default();
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, &format!("drawing.{id}"));
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "bookcase.placement.base");
        assert_eq!(a.session.project(), &before);
        click(&ctx, &mut a, size, "bookcase.verification");
        edit(
            &ctx,
            &mut a,
            size,
            "bookcase.source",
            "My measured shop drawing",
        );
        assert_eq!(
            sawdraft::bookcase::group(a.session.project(), &id)
                .unwrap()
                .2
                .source,
            "My measured shop drawing"
        );
        assert!(
            !sawdraft::bookcase::group(a.session.project(), &id)
                .unwrap()
                .2
                .construction_verified
        );
    }
}

#[test]
fn advanced_menu_actions_close_the_menu_before_opening_the_destination() {
    for key in ["source", "import", "management.open"] {
        let size = Vec2::new(1000., 700.);
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "tools.advanced");
        click(&ctx, &mut a, size, key);
        assert!(
            !a.widget_rects.contains_key("new"),
            "The project menu must close after {key}"
        );
        assert!(a.widget_rects.contains_key(match key {
            "source" => "advanced.text",
            "import" => "import.text",
            _ => "progress.handoff",
        }));
    }
}

#[test]
fn hardware_price_picker_preserves_loaded_units_but_only_offers_count_units() {
    let size = Vec2::new(1600., 1000.);
    let mut p = app().session.project().clone();
    let product = &mut p.hardware[0];
    product.price_unit = PriceUnit::BoardFoot;
    product.price_cents = Some(1250);
    let key = format!("price.{}.unit", product.id);
    let row = format!("catalog.hardware.{}.open", product.id);
    let ctx = egui::Context::default();
    let mut a = with_project(p);
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "settings.project");
    click(&ctx, &mut a, size, "setup.tab.0");
    click(&ctx, &mut a, size, "setup.tab.1");
    click(&ctx, &mut a, size, "project.hardware");
    click(&ctx, &mut a, size, &row);
    click(&ctx, &mut a, size, &key);
    let opened = settle(&ctx, &mut a, size);
    assert!(
        opened.contains("each")
            && opened.contains("pair")
            && opened.contains("set")
            && opened.contains("package"),
        "{opened}"
    );
    assert_eq!(a.session.project(), &before);
    assert!(
        opened.matches("board ft").count() <= 1,
        "The saved selected value may be clipped by scrolling; there must not be an additional board-foot option: {opened}"
    );
    assert!(!opened.contains("linear ft"));
}

#[test]
fn invalid_import_reports_the_error_inside_its_dialog_without_changing_the_project() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "tools.advanced");
        click(&ctx, &mut a, size, "import");
        edit(&ctx, &mut a, size, "import.text", "{ invalid");
        click(&ctx, &mut a, size, "import.preview");
        let error = a.widget_rects["import.error"];
        assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(error));
        assert!(error.bottom() <= a.widget_rects["import.preview"].top());
        assert_eq!(a.session.project(), &before);
    }
}

#[test]
fn catalog_search_expands_the_correct_product_and_removal_is_explicit_and_undoable() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut p = app().session.project().clone();
        let mut unused = p.hardware[0].clone();
        unused.id = "alternate".into();
        unused.name = "Shop alternate".into();
        unused.sku = "ACME-001".into();
        p.hardware.push(unused);
        let mut a = with_project(p);
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.1");
        click(&ctx, &mut a, size, "setup.tab.1");
        click(&ctx, &mut a, size, "project.hardware");
        assert!(
            !a.widget_rects
                .contains_key("catalog.hardware.alternate.name")
        );
        for _ in 0..20 {
            settle(&ctx, &mut a, size);
        }
        assert!(!a.widget_rects.contains_key("defaults.slide"));
        edit(&ctx, &mut a, size, "catalog.hardware.search", "aCmE 001");
        let rows: Vec<_> = a
            .widget_rects
            .keys()
            .filter(|k| k.starts_with("catalog.hardware.") && k.ends_with(".open"))
            .collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(a.session.project(), &before);
        click(&ctx, &mut a, size, "catalog.hardware.alternate.open");
        edit(&ctx, &mut a, size, "catalog.hardware.search", "Shop");
        edit(
            &ctx,
            &mut a,
            size,
            "catalog.hardware.alternate.name",
            "Renamed support",
        );
        assert!(
            a.widget_rects
                .contains_key("catalog.hardware.alternate.name")
        );
        assert_eq!(
            a.session.project().hardware_item("alternate").unwrap().name,
            "Renamed support"
        );
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "catalog.hardware.search.clear");
        edit(&ctx, &mut a, size, "catalog.hardware.search", "ACME");

        click(&ctx, &mut a, size, "catalog.hardware.alternate.remove");
        assert!(a.widget_rects.contains_key("preview.apply"));
        assert!(a.session.project().hardware_item("alternate").is_some());
        click(&ctx, &mut a, size, "preview.cancel");
        assert_eq!(a.session.project(), &before);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.1");
        click(&ctx, &mut a, size, "catalog.hardware.alternate.remove");
        click(&ctx, &mut a, size, "preview.apply");
        assert!(a.session.project().hardware_item("alternate").is_none());
        click(&ctx, &mut a, size, "undo");
        let mut restored = a.session.project().clone();
        restored.revision = before.revision;
        assert_eq!(restored, before);
    }
}
#[test]
fn referenced_catalog_product_explains_why_it_cannot_be_removed() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let id = a
        .session
        .project()
        .hardware_defaults
        .slide_id
        .clone()
        .unwrap();
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "settings.project");
    click(&ctx, &mut a, size, "setup.tab.0");
    click(&ctx, &mut a, size, "setup.tab.1");
    click(&ctx, &mut a, size, "project.hardware");
    click(&ctx, &mut a, size, &format!("catalog.hardware.{id}.open"));
    click(&ctx, &mut a, size, &format!("catalog.hardware.{id}.remove"));
    assert!(
        a.widget_rects
            .contains_key(&format!("catalog.hardware.{id}.remove.reason"))
    );
    for _ in 0..20 {
        settle(&ctx, &mut a, size);
    }
    assert!(
        a.widget_rects["setup.viewport"]
            .contains_rect(a.widget_rects[&format!("catalog.hardware.{id}.remove.reason")])
    );
    assert!(!a.widget_rects.contains_key("preview.apply"));
    assert_eq!(a.session.project(), &before);
}
#[test]
fn new_stock_is_revealed_and_current_measurement_is_accepted_before_removal_review() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "settings.project");
        click(&ctx, &mut a, size, "setup.tab.0");
        click(&ctx, &mut a, size, "setup.tab.3");
        click(&ctx, &mut a, size, "project.stocks");
        edit(&ctx, &mut a, size, "catalog.stock.search", "does not exist");
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "stock.add");
        let id = a.session.project().stocks.last().unwrap().id.clone();
        assert!(
            a.widget_rects
                .contains_key(&format!("catalog.stock.{id}.name"))
        );
        for _ in 0..12 {
            settle(&ctx, &mut a, size);
        }
        assert!(
            a.widget_rects["setup.viewport"]
                .contains_rect(a.widget_rects[&format!("catalog.stock.{id}.name")])
        );
        edit(&ctx, &mut a, size, &format!("stock.{id}.width"), "30");
        click(&ctx, &mut a, size, &format!("catalog.stock.{id}.remove"));
        assert_eq!(a.session.project().stocks.last().unwrap().width, l("30"));
        click(&ctx, &mut a, size, "preview.apply");
        assert_eq!(a.session.project().stocks, before.stocks);
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().stocks.last().unwrap().width, l("30"));
    }
}
#[test]
fn narrow_elevation_gives_long_names_a_separate_line_without_changing_navigation() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut p = upper_app().session.project().clone();
    p.rooms[0].name = "Kitchen and breakfast room".into();
    p.rooms[0].runs[0].name = "Kitchen sink and dishwasher wall".into();
    let mut a = with_project(p);
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.base");
    let title = a.widget_rects["drawing.title"];
    assert!(title.width() > 400.);
    assert!(title.bottom() < a.widget_rects["drawing.preview"].top());
    let y = a.widget_rects["design.room"].center().y;
    for key in [
        "design.run",
        "space.add_wall_direct",
        "space.add_options",
        "setup.room",
    ] {
        assert!((a.widget_rects[key].center().y - y).abs() < 3., "{key}");
    }
    click(&ctx, &mut a, size, "design.run");
    click(&ctx, &mut a, size, "run.wall");
    assert_eq!(a.session.project(), &before);
}

#[test]
fn invalid_catalog_measurement_blocks_removal_until_it_is_corrected() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut p = app().session.project().clone();
    let mut stock = p.stocks[0].clone();
    stock.id = "unused-stock".into();
    p.stocks.push(stock);
    let mut a = with_project(p);
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "settings.project");
    click(&ctx, &mut a, size, "setup.tab.0");
    click(&ctx, &mut a, size, "setup.tab.3");
    click(&ctx, &mut a, size, "project.stocks");
    click(&ctx, &mut a, size, "catalog.stock.unused-stock.open");
    edit(&ctx, &mut a, size, "stock.unused-stock.width", "oops");
    click(&ctx, &mut a, size, "catalog.stock.unused-stock.remove");
    assert!(!a.widget_rects.contains_key("preview.apply"));
    assert!(
        a.widget_rects
            .contains_key("catalog.stock.unused-stock.remove.reason")
    );
    assert_eq!(a.session.project(), &before);
    edit(&ctx, &mut a, size, "stock.unused-stock.width", "30");
    click(&ctx, &mut a, size, "catalog.stock.unused-stock.remove");
    assert!(a.widget_rects.contains_key("preview.apply"));
    assert_eq!(a.session.project().stocks.last().unwrap().width, l("30"));
}

fn selection_app(length: &str) -> DesignerApp {
    let mut p = app().session.project().clone();
    let run = &mut p.rooms[0].runs[0];
    run.length = l(length);
    run.fitting_allowance = Length::ZERO;
    run.x = Length::ZERO;
    for (id, x) in [("select-a", "0"), ("select-b", "30")] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.width = l("30");
        c.offset = l(x);
        run.cabinets.push(c);
    }
    with_project(p)
}
fn modifier_click(
    ctx: &egui::Context,
    a: &mut DesignerApp,
    size: Vec2,
    key: &str,
    modifiers: Modifiers,
) {
    settle(ctx, a, size);
    let pos = a.widget_rects[key].center();
    for pressed in [true, false] {
        frame(
            ctx,
            a,
            size,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers,
                },
            ],
        );
    }
    settle(ctx, a, size);
}
fn select_two(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2) {
    settle(ctx, a, size);
    click(ctx, a, size, "drawing.select-a");
    modifier_click(
        ctx,
        a,
        size,
        "drawing.select-b",
        Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    );
    assert!(settle(ctx, a, size).contains("2 cabinets selected"));
}
#[test]
fn ctrl_click_toggles_whole_cabinets_and_plain_click_restores_the_single_editor() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = selection_app("120");
        let before = a.session.project().clone();
        select_two(&ctx, &mut a, size);
        assert!(a.widget_rects.contains_key("selection.duplicate"));
        assert!(!a.widget_rects.contains_key("cabinet.width"));
        click(&ctx, &mut a, size, "drawing.preview");
        frame(
            &ctx,
            &mut a,
            size,
            vec![Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        settle(&ctx, &mut a, size);
        assert_eq!(a.session.project(), &before);
        assert!(!a.widget_rects.contains_key("selection.duplicate"));
        click(&ctx, &mut a, size, "drawing.preview");
        assert!(a.widget_rects.contains_key("selection.duplicate"));

        assert_eq!(a.session.project(), &before);
        modifier_click(
            &ctx,
            &mut a,
            size,
            "drawing.select-b",
            Modifiers {
                ctrl: true,
                command: true,
                ..Modifiers::NONE
            },
        );
        assert!(!a.widget_rects.contains_key("selection.duplicate"));
        assert_eq!(a.selected, "select-a");
        modifier_click(
            &ctx,
            &mut a,
            size,
            "drawing.select-b",
            Modifiers {
                command: true,
                mac_cmd: true,
                ..Modifiers::NONE
            },
        );
        assert!(a.widget_rects.contains_key("selection.duplicate"));
        click(&ctx, &mut a, size, "drawing.select-a");
        assert!(a.widget_rects.contains_key("cabinet.width"));
        assert!(!a.widget_rects.contains_key("selection.delete"));
        assert_eq!(a.session.project(), &before);
    }
}
#[test]
fn multiple_cabinet_duplicate_and_delete_actions_are_atomic_and_one_undo_step() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = selection_app("120");
        let before = a.session.project().clone();
        select_two(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "selection.duplicate");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 4);
        assert!(a.widget_rects.contains_key("selection.duplicate"));
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 2);
        assert!(!a.session.can_undo());
        assert!(!a.widget_rects.contains_key("selection.duplicate"));
        select_two(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "selection.delete");
        assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
        click(&ctx, &mut a, size, "undo");
        let mut restored = a.session.project().clone();
        restored.revision = before.revision;
        assert_eq!(restored, before);
        assert!(!a.session.can_undo());
    }
}
#[test]
fn selection_failure_leaves_the_design_and_selection_unchanged() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("90");
    let before = a.session.project().clone();
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "selection.duplicate");
    let text = settle(&ctx, &mut a, size);
    assert!(text.contains("No copies were added"), "{text}");
    assert_eq!(a.session.project(), &before);
    assert!(a.widget_rects.contains_key("selection.duplicate"));
    assert!(!a.session.can_undo());
}
#[test]
fn keyboard_delete_removes_the_selection_but_text_editing_protects_it() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.run_length");
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    settle(&ctx, &mut a, size);
    assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 2);
    // Finish the field edit, then use the canvas selection action.
    edit(&ctx, &mut a, size, "design.run_length", "120");
    click(&ctx, &mut a, size, "selection.only.select-a");
    modifier_click(
        &ctx,
        &mut a,
        size,
        "drawing.select-b",
        Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    );
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::Key {
            key: Key::Delete,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    settle(&ctx, &mut a, size);
    assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
    click(&ctx, &mut a, size, "undo");
    assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 2);
}
#[test]
fn changing_destination_clears_multiple_selection_and_clear_selection_keeps_the_project() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    let before = a.session.project().clone();
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "destination.Plans");
    click(&ctx, &mut a, size, "destination.Design");
    assert!(!a.widget_rects.contains_key("selection.duplicate"));
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "selection.clear");
    assert!(!a.widget_rects.contains_key("selection.duplicate"));
    assert_eq!(a.session.project(), &before);
}
#[test]
fn dragging_while_multiple_cabinets_are_selected_cannot_move_just_one_of_them() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    let before = a.session.project().clone();
    select_two(&ctx, &mut a, size);
    let start = a.widget_rects["drawing.select-a"].center();
    let end = start + Vec2::new(60., 0.);
    frame(
        &ctx,
        &mut a,
        size,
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
    frame(&ctx, &mut a, size, vec![Event::PointerMoved(end)]);
    frame(
        &ctx,
        &mut a,
        size,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    settle(&ctx, &mut a, size);
    assert_eq!(a.session.project(), &before);
    assert!(a.widget_rects.contains_key("selection.duplicate"));
}

#[test]
fn deleting_started_selected_cabinets_requires_review_and_cancel_keeps_the_selection() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    let part = a
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "select-a" && p.ready)
        .unwrap()
        .id
        .clone();
    a.session.mark_progress(&part, BuildState::Cut).unwrap();
    let before = a.session.project().clone();
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "selection.delete");
    assert!(a.widget_rects.contains_key("preview.apply"));
    assert_eq!(a.session.project(), &before);
    click(&ctx, &mut a, size, "preview.cancel");
    assert!(a.widget_rects.contains_key("selection.duplicate"));
    assert_eq!(a.session.project(), &before);
    click(&ctx, &mut a, size, "selection.delete");
    click(&ctx, &mut a, size, "preview.apply");
    assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
    assert_eq!(a.session.project().progress, before.progress);
    assert!(!a.widget_rects.contains_key("selection.delete"));
    click(&ctx, &mut a, size, "undo");
    assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 2);
    assert_eq!(a.session.project().progress, before.progress);
}
#[test]
fn switching_island_face_clears_multiple_selection() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    let mut p = a.session.project().clone();
    p.rooms[0].runs[0].kind = RunKind::Island;
    a = with_project(p);
    select_two(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "layout.fit_details");
    click(&ctx, &mut a, size, "layout.row.1");
    assert!(!a.widget_rects.contains_key("selection.duplicate"));
    assert!(a.cabinet_id.is_none());
}

#[test]
fn appliance_copy_is_visible_and_undoable_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let mut p = a.session.project().clone();
        let mut o =
            sawdraft::appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 0, l("0"));
        o.id = "dishwasher".into();
        p.rooms[0].runs[0].appliance_openings.push(o);
        a.session = sawdraft::application::Session::new(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.dishwasher");
        let r = a.widget_rects["layout.opening.duplicate"];
        assert!(Rect::from_min_size(Pos2::ZERO, size).contains(r.center()));
        click(&ctx, &mut a, size, "layout.opening.duplicate");
        let openings = &a.session.project().rooms[0].runs[0].appliance_openings;
        assert_eq!(openings.len(), 2);
        assert_eq!(openings[1].offset, l("24"));
        assert_eq!(a.selected, openings[1].id);
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            a.session.project().rooms[0].runs[0]
                .appliance_openings
                .len(),
            1
        );
    }
}

#[test]
fn appliances_have_one_direct_chooser_and_hoods_live_with_uppers() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.1");
        for choice in [
            "Range",
            "Dishwasher",
            "Cooktop",
            "WallOven",
            "CustomAppliance",
        ] {
            assert!(
                a.widget_rects
                    .contains_key(&format!("insert.choice.{choice}"))
            );
        }
        assert!(!a.widget_rects.contains_key("insert.choice.RangeHood"));
        assert!(!a.widget_rects.contains_key("insert.more_appliances"));
        click(&ctx, &mut a, size, "insert.band.upper");
        click(&ctx, &mut a, size, "insert.category.1");
        assert!(a.widget_rects.contains_key("insert.choice.RangeHood"));
        assert!(a.widget_rects.contains_key("insert.choice.Microwave"));
        assert!(!a.widget_rects.contains_key("insert.choice.Dishwasher"));
        click(&ctx, &mut a, size, "insert.choice.RangeHood");
        click(&ctx, &mut a, size, "insert.add");
        let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
        assert_eq!(o.kind, ApplianceKind::RangeHood);
        assert_eq!(o.mount_height, l("66"));
        assert_eq!(o.height, l("18"));
    }
}

#[test]
fn adjacent_upper_crown_controls_work_at_both_sizes_and_show_rejection_locally() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let mut p = a.session.project().clone();
        p.rooms[0].runs[0].fitting_allowance = l("0");
        for (id, x) in [("left", "0"), ("middle", "30"), ("right", "60")] {
            let mut c = Cabinet::preset(CabinetKind::Upper, id);
            c.id = id.into();
            c.offset = l(x);
            c.width = l("30");
            c.height = l("54");
            c.mount_height = l("54");
            p.rooms[0].runs[0].cabinets.push(c);
        }
        a.session = sawdraft::application::Session::new(p);
        settle(&ctx, &mut a, size);
        for id in ["right", "middle", "left"] {
            click(&ctx, &mut a, size, &format!("drawing.{id}"));
            click(&ctx, &mut a, size, "crown.style");
            click(&ctx, &mut a, size, "crown.style.SquareStepped");
            assert!(
                a.session.project().cabinet(id).unwrap().2.crown.is_some(),
                "{id}: {}",
                settle(&ctx, &mut a, size)
            );
        }
        // A full-height cabinet locked against the ceiling cannot also take four inches of crown.
        let mut p = a.session.project().clone();
        let c = p.cabinet_mut("left").unwrap();
        c.crown = None;
        c.height = l("54");
        c.height_locked = true;
        a.session = sawdraft::application::Session::new(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "crown.style");
        click(&ctx, &mut a, size, "crown.style.SquareStepped");
        assert!(
            a.session
                .project()
                .cabinet("left")
                .unwrap()
                .2
                .crown
                .is_none()
        );
        assert!(a.widget_rects.contains_key("crown.error"));
    }
}

#[test]
fn replace_layout_keeps_custom_dimensions_and_updates_the_elevation_and_hardware() {
    use sawdraft::planning::BaseFrontLayout;
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        for single_door in [false, true] {
            let ctx = egui::Context::default();
            let mut a = app();
            let mut p = a.session.project().clone();
            let mut c = Cabinet::preset(CabinetKind::Base, "Beside the sink");
            BaseFrontLayout::TwoDrawers.apply(&mut c);
            c.id = "replace".into();
            c.width = l("29 1/2");
            c.height = l("35");
            c.depth = l("24 1/4");
            c.offset = l("6 3/4");
            if single_door {
                c.sections[0].fronts[1].kind = FrontKind::Door;
            }
            p.rooms[0].runs[0].cabinets.push(c.clone());
            a.session = sawdraft::application::Session::new(p);
            settle(&ctx, &mut a, size);
            click(&ctx, &mut a, size, "drawing.replace");
            let text = settle(&ctx, &mut a, size);
            assert!(text.contains("Replace cabinet layout"));
            click(&ctx, &mut a, size, "cabinet.fronts");
            click(&ctx, &mut a, size, "cabinet.fronts.0");
            let changed = a.session.project().cabinet("replace").unwrap().2;
            assert_eq!(changed.name, "Beside the sink");
            assert_eq!(changed.sections[0].fronts.len(), 3);
            assert!(
                changed.sections[0]
                    .fronts
                    .iter()
                    .all(|f| f.kind == FrontKind::Drawer)
            );
            let mut shell = changed.clone();
            shell.sections[0].fronts = c.sections[0].fronts.clone();
            assert_eq!(shell, c);
            let slides: u32 = a
                .session
                .design()
                .hardware
                .iter()
                .filter(|h| {
                    h.cabinet_id == "replace"
                        && a.session
                            .project()
                            .hardware_item(&h.hardware_id)
                            .is_some_and(|h| h.kind == HardwareKind::Slide)
                })
                .map(|h| h.quantity)
                .sum();
            assert_eq!(slides, 3);
            click(&ctx, &mut a, size, "undo");
            assert_eq!(a.session.project().cabinet("replace").unwrap().2, &c);
        }
    }
}

#[test]
fn replacing_a_layout_with_cut_drawer_parts_requires_review_and_can_be_cancelled() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = selection_app("120");
    let part = a
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "select-a" && p.role.starts_with("drawer-") && p.ready)
        .expect("ready drawer part")
        .id
        .clone();
    a.session.mark_progress(&part, BuildState::Cut).unwrap();
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.select-a");
    click(&ctx, &mut a, size, "cabinet.fronts");
    click(&ctx, &mut a, size, "cabinet.fronts.3");
    assert!(a.widget_rects.contains_key("preview.apply"));
    assert_eq!(a.session.project(), &before);
    click(&ctx, &mut a, size, "preview.cancel");
    assert_eq!(a.session.project(), &before);
}

#[test]
fn new_wall_does_not_take_the_previous_walls_opening() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        for kind in [
            ObstacleKind::Window,
            ObstacleKind::Door,
            ObstacleKind::PassThrough,
        ] {
            let ctx = egui::Context::default();
            let mut a = app();
            let p = sawdraft::layout::add_wall_opening(
                a.session.project(),
                "wall",
                0,
                kind,
                "Original opening",
                l("30"),
                l("36"),
                l("30"),
                if kind == ObstacleKind::Window {
                    l("42")
                } else {
                    l("0")
                },
            )
            .unwrap();
            let opening = p.rooms[0].obstacles[0].clone();
            a.session = sawdraft::application::Session::new(p);
            settle(&ctx, &mut a, size);
            assert!(
                a.widget_rects
                    .contains_key(&format!("drawing.{}", opening.id))
            );
            click(&ctx, &mut a, size, "space.add_wall_direct");
            assert_eq!(a.session.project().rooms[0].runs.len(), 2);
            assert!(
                !a.widget_rects
                    .contains_key(&format!("drawing.{}", opening.id)),
                "New wall inherited {kind:?}"
            );
            let added_wall = a.session.project().rooms[0].runs.last().unwrap();
            let gaps =
                sawdraft::layout::gaps(a.session.project(), &added_wall.id, 0, l("54"), l("54"));
            assert_eq!(gaps.len(), 1, "New wall has an invisible opening reserve");
            assert_eq!(
                (gaps[0].start, gaps[0].end),
                (l("0"), added_wall.length - added_wall.fitting_allowance)
            );
            assert_eq!(a.session.project().rooms[0].obstacles[0], opening);
            click(&ctx, &mut a, size, "undo");
            assert!(
                a.widget_rects
                    .contains_key(&format!("drawing.{}", opening.id))
            );
            assert_eq!(a.session.project().rooms[0].obstacles[0], opening);
        }
    }
}

#[test]
fn legacy_openings_are_attributed_before_adding_a_wall_and_ambiguous_ones_can_be_claimed() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let mut p = sawdraft::layout::add_wall_opening(
            a.session.project(),
            "wall",
            0,
            ObstacleKind::Window,
            "Old window",
            l("30"),
            l("36"),
            l("30"),
            l("42"),
        )
        .unwrap();
        p.rooms[0].obstacles[0].wall_face = None;
        let original = p.rooms[0].obstacles[0].clone();
        a.session = sawdraft::application::Session::new(p.clone());
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "space.add_wall_direct");
        assert!(
            !a.widget_rects
                .contains_key(&format!("drawing.{}", original.id))
        );
        assert_eq!(
            a.session.project().rooms[0].obstacles[0]
                .wall_face
                .as_ref()
                .unwrap()
                .run_id,
            "wall"
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms[0].obstacles[0], original);
        // Already ambiguous older files are preserved until the owner is explicitly chosen.
        let mut second = p.rooms[0].runs[0].clone();
        second.id = "second".into();
        second.name = "Other wall".into();
        p.rooms[0].runs.push(second);
        a.session = sawdraft::application::Session::new(p);
        settle(&ctx, &mut a, size);
        assert!(
            !a.widget_rects
                .contains_key(&format!("drawing.{}", original.id))
        );
        click(&ctx, &mut a, size, "setup.room");
        click(&ctx, &mut a, size, &format!("room.record.{}", original.id));
        assert!(settle(&ctx, &mut a, size).contains("No wall assigned"));
        click(&ctx, &mut a, size, "wall.assign");
        let mut assigned = a.session.project().rooms[0].obstacles[0].clone();
        assert_eq!(assigned.wall_face.take().unwrap().run_id, "wall");
        assert_eq!(assigned, original);
        click(&ctx, &mut a, size, "design.run");
        click(&ctx, &mut a, size, "run.second");
        assert!(
            !a.widget_rects
                .contains_key(&format!("drawing.{}", original.id))
        );
        // The new wall gets its own independent record, and removing it cannot delete the first.
        click(&ctx, &mut a, size, "opening.menu");
        click(&ctx, &mut a, size, "opening.add.window");
        click(&ctx, &mut a, size, "wall.add");
        assert_eq!(a.session.project().rooms[0].obstacles.len(), 2);
        let second = a.session.project().rooms[0].obstacles[1].clone();
        assert_eq!(second.wall_face.as_ref().unwrap().run_id, "second");
        assert_ne!(second.id, original.id);
        click(&ctx, &mut a, size, "wall.delete");
        assert_eq!(a.session.project().rooms[0].obstacles.len(), 1);
        assert_eq!(a.session.project().rooms[0].obstacles[0].id, original.id);
    }
}

#[test]
fn second_wall_accepts_a_cabinet_two_ranges_and_another_cabinet() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1600., 1000.);
    let mut a = app();
    let mut p = a.session.project().clone();
    p.rooms[0].runs[0].x = l("0");
    p.rooms[0].runs[0].length = l("144");
    let mut c = Cabinet::preset(CabinetKind::Base, "Already on first wall");
    c.offset = l("90");
    c.width = l("30");
    p.rooms[0].runs[0].cabinets.push(c);
    a.session = sawdraft::application::Session::new(p);
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "space.add_wall_direct");
    for choice in ["ThreeDrawers", "Range", "Range", "ThreeDrawers"] {
        click(&ctx, &mut a, size, "design.add");
        if choice == "Range" {
            click(&ctx, &mut a, size, "insert.category.1");
        }
        click(&ctx, &mut a, size, &format!("insert.choice.{choice}"));
        edit(&ctx, &mut a, size, "insert.width", "30");
        click(&ctx, &mut a, size, "insert.add");
    }
    let text = settle(&ctx, &mut a, size);
    assert_eq!(
        a.session.project().rooms[0].runs[1]
            .appliance_openings
            .len(),
        2,
        "{text}"
    );
    assert_eq!(
        a.session.project().rooms[0].runs[1].cabinets.len(),
        2,
        "{text}"
    );
}

#[path = "support/upper_settings.rs"]
mod upper_fixture;
#[test]
fn top_box_height_edits_apply_to_room_project_and_can_return_to_inheritance() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = DesignerApp::new(
            upper_fixture::fixture(),
            Some(std::env::temp_dir().join(format!("upper-ui-{}.json", uuid::Uuid::new_v4()))),
        );
        a.session.path = None;
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.kitchen-a");
        edit(&ctx, &mut a, size, "upper.top_height", "16");
        assert_eq!(
            upper_fixture::height(a.session.project(), "kitchen-a"),
            l("16")
        );
        click(&ctx, &mut a, size, "upper.apply_room");
        assert_eq!(
            upper_fixture::height(a.session.project(), "kitchen-b"),
            l("16")
        );
        assert_eq!(a.session.project().rooms[0].top_box_height, Some(l("16")));
        click(&ctx, &mut a, size, "upper.apply_project");
        assert_eq!(
            upper_fixture::height(a.session.project(), "laundry-a"),
            l("16")
        );
        assert_eq!(a.session.project().top_box_height, Some(l("16")));
        click(&ctx, &mut a, size, "drawing.kitchen-b");
        edit(&ctx, &mut a, size, "upper.top_height", "18");
        assert_eq!(
            upper_fixture::height(a.session.project(), "kitchen-b"),
            l("18")
        );
        click(&ctx, &mut a, size, "upper.inherit");
        assert_eq!(
            upper_fixture::height(a.session.project(), "kitchen-b"),
            l("16")
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            upper_fixture::height(a.session.project(), "kitchen-b"),
            l("18")
        );
    }
}
#[test]
fn refrigerator_gap_and_manual_box_height_are_editable_without_digging_into_position() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let mut p = a.session.project().clone();
        let mut o = sawdraft::appliances::preset(
            ApplianceKind::Refrigerator,
            &p.rooms[0].runs[0],
            0,
            l("0"),
        );
        o.id = "fridge".into();
        o.height = l("74");
        p.rooms[0].runs[0].appliance_openings.push(o);
        let p = sawdraft::layout::add_fridge_upper(&p, "fridge").unwrap();
        let id = p.rooms[0].runs[0].cabinets[0].id.clone();
        a.session = sawdraft::application::Session::new(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, &format!("drawing.{id}"));
        edit(&ctx, &mut a, size, "fridge.gap", "2");
        let c = a.session.project().cabinet(&id).unwrap().2;
        assert_eq!((c.mount_height, c.height), (l("76"), l("32")));
        edit(&ctx, &mut a, size, "cabinet.height", "20");
        let c = a.session.project().cabinet(&id).unwrap().2;
        assert_eq!(c.height, l("20"));
        assert!(!c.above_appliance.as_ref().unwrap().auto_height);
        edit(&ctx, &mut a, size, "fridge.gap", "3");
        let c = a.session.project().cabinet(&id).unwrap().2;
        assert_eq!((c.mount_height, c.height), (l("77"), l("20")));
        click(&ctx, &mut a, size, "fridge.auto_height");
        assert_eq!(a.session.project().cabinet(&id).unwrap().2.height, l("31"));
    }
}
#[test]
fn rejected_oversized_insertion_keeps_the_dialog_fields_and_accepted_project() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = DesignerApp::new(
        house_walls::fixture(),
        Some(std::env::temp_dir().join(format!("invalid-insert-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "design.run");
    click(&ctx, &mut a, size, "run.west");
    let before = a.session.project().clone();
    click(&ctx, &mut a, size, "design.add");
    click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
    edit(&ctx, &mut a, size, "insert.width", "80");
    let text = settle(&ctx, &mut a, size);
    assert!(text.contains("Not added to West Wall"), "{text}");
    click(&ctx, &mut a, size, "insert.add");
    assert_eq!(a.session.project(), &before);
    assert!(
        a.widget_rects.contains_key("insert.width") && a.widget_rects.contains_key("insert.cancel")
    );
    assert!(!a.widget_rects.contains_key("insert.separate_elevation"));
}

#[test]
fn top_height_change_of_a_cut_box_is_reviewed_and_cancellable() {
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    let mut a = DesignerApp::new(
        upper_fixture::fixture(),
        Some(std::env::temp_dir().join(format!("upper-review-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    let top_id = sawdraft::upper_layout::small_top(a.session.project(), "kitchen-a")
        .unwrap()
        .id
        .clone();
    let part = a
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == top_id && p.ready && p.role.contains("side"))
        .unwrap()
        .id
        .clone();
    a.session.mark_progress(&part, BuildState::Cut).unwrap();
    let before = a.session.project().clone();
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.kitchen-a");
    edit(&ctx, &mut a, size, "upper.top_height", "16");
    assert!(a.widget_rects.contains_key("preview.apply"));
    assert_eq!(a.session.project(), &before);
    click(&ctx, &mut a, size, "preview.cancel");
    assert_eq!(a.session.project(), &before);
}

#[path = "support/house_walls.rs"]
mod house_walls;
#[test]
fn linked_fridge_above_floor_edit_sets_the_gap_instead_of_being_silently_reset() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = DesignerApp::new(
            house_walls::fixture(),
            Some(std::env::temp_dir().join(format!("house-repro-{}.json", uuid::Uuid::new_v4()))),
        );
        a.session.path = None;
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.fridge-upper");
        edit(&ctx, &mut a, size, "cabinet.height", "30");
        edit(&ctx, &mut a, size, "cabinet.mount", "78");
        let c = a.session.project().cabinet("fridge-upper").unwrap().2;
        assert_eq!((c.mount_height, c.height), (l("78"), l("30")));
        assert_eq!(
            c.above_appliance.as_ref().unwrap().gap_above_opening,
            l("6")
        );
    }
}

#[test]
fn older_west_wall_accepts_a_cabinet_directly_without_changing_south_or_coordinates() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = DesignerApp::new(
            house_walls::fixture(),
            Some(
                std::env::temp_dir()
                    .join(format!("independent-west-{}.json", uuid::Uuid::new_v4())),
            ),
        );
        a.session.path = None;
        let before = a.session.project().clone();
        settle(&ctx, &mut a, size);
        assert!(!a.widget_rects.contains_key("design.separate_elevation"));
        click(&ctx, &mut a, size, "drawing.fridge-upper");
        click(&ctx, &mut a, size, "design.run");
        click(&ctx, &mut a, size, "run.west");
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.band.lower");
        click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
        edit(&ctx, &mut a, size, "insert.width", "36");
        assert!(!a.widget_rects.contains_key("insert.feedback"));
        assert_eq!(a.session.project(), &before);
        click(&ctx, &mut a, size, "insert.add");
        let west = &a.session.project().rooms[0].runs[1];
        assert_eq!(west.cabinets.len(), 2);
        assert_eq!(
            (west.cabinets[1].offset, west.cabinets[1].width),
            (l("96"), l("36"))
        );
        assert_eq!((west.x, west.y, west.rotation), (l("0"), l("12"), 0));
        assert_eq!(
            a.session.project().rooms[0].runs[0],
            before.rooms[0].runs[0]
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms, before.rooms);
    }
}

#[test]
fn independent_walls_have_no_positioning_mode_or_repair_controls() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = DesignerApp::new(
            house_walls::fixture(),
            Some(
                std::env::temp_dir()
                    .join(format!("no-position-mode-{}.json", uuid::Uuid::new_v4())),
            ),
        );
        a.session.path = None;
        let before = a.session.project().clone();
        let text = settle(&ctx, &mut a, size);
        assert!(!text.contains("shares its saved room position"));
        click(&ctx, &mut a, size, "drawing.preview");
        assert!(!a.widget_rects.contains_key("design.separate_elevation"));
        click(&ctx, &mut a, size, "drawing.preview");
        click(&ctx, &mut a, size, "space.menu");
        click(&ctx, &mut a, size, "space.run_details");
        let text = settle(&ctx, &mut a, size);
        assert!(!text.contains("Include in measured room layout"));
        assert!(!text.contains("Room position (advanced)"));
        assert_eq!(a.session.project(), &before);
    }
}

#[test]
fn fridge_mount_gap_equivalence_reopen_undo_and_invalid_edits_are_coherent() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = DesignerApp::new(
        house_walls::fixture(),
        Some(std::env::temp_dir().join(format!("house-fridge-{}.json", uuid::Uuid::new_v4()))),
    );
    a.session.path = None;
    settle(&ctx, &mut a, size);
    click(&ctx, &mut a, size, "drawing.fridge-upper");
    // Automatic gap alone yields the same 30-high box at78 as shrink36→30/move72→78.
    edit(&ctx, &mut a, size, "fridge.gap", "6");
    let c = a.session.project().cabinet("fridge-upper").unwrap().2;
    assert_eq!((c.mount_height, c.height), (l("78"), l("30")));
    let accepted = a.session.project().clone();
    let reopened =
        sawdraft::persistence::parse_project(&serde_json::to_string(&accepted).unwrap()).unwrap();
    assert_eq!(accepted, reopened);
    for invalid in ["71", "108"] {
        edit(&ctx, &mut a, size, "cabinet.mount", invalid);
        assert_eq!(a.session.project(), &accepted);
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Not applied") && text.contains("Accepted value"),
            "{text}"
        );
    }
    edit(&ctx, &mut a, size, "cabinet.mount", "80");
    let c = a.session.project().cabinet("fridge-upper").unwrap().2;
    assert_eq!((c.mount_height, c.height), (l("80"), l("28")));
    assert_eq!(
        c.above_appliance.as_ref().unwrap().gap_above_opening,
        l("8")
    );
    click(&ctx, &mut a, size, "undo");
    assert_eq!(
        a.session.project().cabinet("fridge-upper"),
        accepted.cabinet("fridge-upper")
    );
    let mut locked = a.session.project().clone();
    locked.cabinet_mut("fridge-upper").unwrap().position_locked = true;
    a.session.apply(a.session.preview_project(locked)).unwrap();
    let locked = a.session.project().clone();
    edit(&ctx, &mut a, size, "cabinet.mount", "79");
    assert_eq!(a.session.project(), &locked);
}

#[test]
fn ambiguous_non_opening_site_record_has_a_working_wall_assignment_and_undo() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut p = house_walls::fixture();
        for run in &mut p.rooms[0].runs {
            run.cabinets.clear();
            run.appliance_openings.clear();
        }
        let record = Obstacle {
            wall_face: None,
            id: "pipe".into(),
            name: "Pipe chase".into(),
            kind: ObstacleKind::Plumbing,
            x: l("42"),
            y: l("12"),
            z: l("0"),
            width: l("10"),
            depth: l("4"),
            height: l("80"),
            clearance: l("1"),
        };
        p.rooms[0].obstacles.push(record.clone());
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "design.run");
        click(&ctx, &mut a, size, "run.west");
        click(&ctx, &mut a, size, "setup.room");
        click(&ctx, &mut a, size, "room.record.pipe");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("No wall assigned"), "{text}");
        click(&ctx, &mut a, size, "site.assign");
        let mut actual = a.session.project().rooms[0].obstacles[0].clone();
        assert_eq!(actual.wall_face.take().unwrap().run_id, "west");
        assert_eq!(actual, record);
        assert!(!a.widget_rects.contains_key("site.assign"));
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms[0].obstacles[0], record);
    }
}

#[test]
fn room_menu_can_create_a_third_and_more_rooms_repeatedly() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        let original = a.session.project().rooms[0].clone();
        for count in 2..=10 {
            click(&ctx, &mut a, size, "design.room");
            click(&ctx, &mut a, size, "space.add_room");
            let text = settle(&ctx, &mut a, size);
            assert_eq!(a.session.project().rooms.len(), count, "{text}");
            assert_eq!(a.room_id, a.session.project().rooms[count - 1].id);
            edit(&ctx, &mut a, size, "room.name", &format!("Room {count}"));
            click(&ctx, &mut a, size, "room.add_wall");
            assert!(
                a.session.project().rooms[count - 1]
                    .runs
                    .iter()
                    .any(|r| r.id == a.run_id)
            );
            assert_eq!(a.session.project().rooms[0], original);
        }
        click(&ctx, &mut a, size, "design.room");
        assert!(
            !a.widget_rects["design.rooms.viewport"].intersects(a.widget_rects["space.add_room"])
        );
        let last = a.session.project().rooms[9].id.clone();
        click(&ctx, &mut a, size, &format!("room.{last}"));
        assert_eq!(a.room_id, last);
        click(&ctx, &mut a, size, "undo"); // last room's wall
        click(&ctx, &mut a, size, "undo"); // its name
        click(&ctx, &mut a, size, "undo"); // the room itself
        assert_eq!(a.session.project().rooms.len(), 9);
        assert!(a.session.project().rooms.iter().any(|r| r.id == a.room_id));
        click(&ctx, &mut a, size, "design.room");
        click(&ctx, &mut a, size, "space.add_room");
        assert_eq!(a.session.project().rooms.len(), 10);
        let path =
            std::env::temp_dir().join(format!("ten-rooms-{}.cabinet.json", uuid::Uuid::new_v4()));
        sawdraft::persistence::save_project(a.session.project(), &path).unwrap();
        assert_eq!(
            sawdraft::persistence::load_project(&path).unwrap(),
            *a.session.project()
        );
        std::fs::remove_file(path).unwrap();
    }
}

#[path = "internal/repeat_use_ui.rs"]
mod repeat_use;

#[path = "internal/island_ui.rs"]
mod island_workflow;

#[test]
fn clean_populated_project_new_does_not_submit_the_previous_frames_draft() {
    if creation_support::isolated(
        "clean_populated_project_new_does_not_submit_the_previous_frames_draft",
    ) {
        return;
    }
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        add_drawers(&ctx, &mut a, size);
        let dir =
            std::env::temp_dir().join(format!("sawdraft-replace-frame-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        a.session.save_as(&dir.join("Saved.cabinet.json")).unwrap();
        let outgoing = a.session.project().id.clone();
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "new");
        assert_eq!(a.session.project().id, outgoing);
        create_named(&ctx, &mut a, size, &dir);
        for _ in 0..15 {
            frame(&ctx, &mut a, size, vec![]);
        }
        assert_ne!(a.session.project().id, outgoing);
        assert!(!a.session.dirty);
        assert!(
            !a.widget_rects.contains_key("preview.cancel"),
            "New must not create a proposal from the outgoing project"
        );
        assert!(
            a.session
                .project()
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .all(|r| r.cabinets.is_empty())
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn opening_distinct_snapshots_with_equal_identity_and_revision_keeps_the_incoming_design() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        add_drawers(&ctx, &mut a, size);
        let dir =
            std::env::temp_dir().join(format!("sawdraft-open-snapshots-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let first = dir.join("First.cabinet.json");
        let second = dir.join("Second.cabinet.json");
        a.session.save_as(&first).unwrap();
        let original = a.session.project().clone();
        let mut incoming = original.clone();
        incoming.name = "Different snapshot, identical ID and revision".into();
        let mut cabinet = Cabinet::preset(CabinetKind::Base, "Incoming cabinet");
        cabinet.offset = l("36");
        incoming.rooms[0].runs[0].cabinets.push(cabinet);
        sawdraft::persistence::save_project(&incoming, &second).unwrap();
        for _ in 0..3 {
            a.queue_open_project(second.clone());
            for _ in 0..12 {
                frame(&ctx, &mut a, size, vec![]);
            }
            assert_eq!(*a.session.project(), incoming);
            assert!(!a.session.dirty);
            assert!(!a.widget_rects.contains_key("preview.cancel"));
            frame(
                &ctx,
                &mut a,
                size,
                vec![Event::Key {
                    key: Key::S,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                }],
            );
            assert_eq!(
                sawdraft::persistence::load_project(&second).unwrap(),
                incoming
            );
            a.queue_open_project(first.clone());
            for _ in 0..12 {
                frame(&ctx, &mut a, size, vec![]);
            }
            assert_eq!(*a.session.project(), original);
            assert!(!a.session.dirty);
        }
        let broken = dir.join("Truncated.cabinet.json");
        std::fs::write(&broken, b"{broken").unwrap();
        a.queue_open_project(broken);
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("JSON"));
        assert_eq!(*a.session.project(), original);
        assert_eq!(a.session.path, Some(first));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
#[test]
fn dirty_open_can_cancel_choice_then_flush_without_losing_the_incoming_document() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        // Freeze timer saves so Open must flush the accepted edits.
        a.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
        add_drawers(&ctx, &mut a, size);
        let dir =
            std::env::temp_dir().join(format!("sawdraft-open-dirty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let first = dir.join("First.cabinet.json");
        let second = dir.join("Second.cabinet.json");
        a.session.save_as(&first).unwrap();
        let mut incoming = a.session.project().clone();
        incoming.name = "Incoming saved project".into();
        sawdraft::persistence::save_project(&incoming, &second).unwrap();
        edit(&ctx, &mut a, size, "design.run_length", "108");
        let work = a.session.project().clone();
        let checkpoint = a.session.save_recovery().unwrap().unwrap();
        let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
        a.set_open_picker(Box::new(|| None));
        click(&ctx, &mut a, size, "file.menu");
        click(&ctx, &mut a, size, "open");
        assert_eq!(*a.session.project(), work);
        assert!(sawdraft::persistence::recovery_path(&first).exists());
        a.queue_open_project(dir.join("Missing.cabinet.json"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while a.pending_transition().is_some() || !a.report_status().contains("Could not open") {
            settle(&ctx, &mut a, size);
            assert!(
                std::time::Instant::now() < deadline,
                "failed Open did not finish"
            );
            std::thread::yield_now();
        }
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Could not open project:"));
        assert_eq!(*a.session.project(), work);
        assert!(a.session.can_undo());
        a.queue_open_project(second.clone());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while a.session.path.as_ref() != Some(&second) {
            settle(&ctx, &mut a, size);
            assert!(std::time::Instant::now() < deadline, "Open did not finish");
            std::thread::yield_now();
        }
        assert!(!a.widget_rects.contains_key("unsaved.cancel"));
        assert_eq!(sawdraft::persistence::load_project(&first).unwrap(), work);
        assert_eq!(*a.session.project(), incoming);
        assert!(!a.session.dirty);
        assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn freezer_upper_can_be_added_from_the_canvas_or_details_and_reused_after_delete() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut p = app().session.project().clone();
        let mut o =
            sawdraft::appliances::preset(ApplianceKind::Freezer, &p.rooms[0].runs[0], 0, l("30"));
        o.id = "freezer".into();
        o.model = "Selected freezer".into();
        o.source = "User supplied opening".into();
        p.rooms[0].runs[0].appliance_openings.push(o.clone());
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        assert!(a.widget_rects.contains_key("drawing.fridge-upper:freezer"));
        click(&ctx, &mut a, size, "drawing.preview");
        assert!(!a.widget_rects.contains_key("drawing.fridge-upper:freezer"));
        click(&ctx, &mut a, size, "drawing.preview");
        for cycle in 0..3 {
            if cycle == 1 {
                click(&ctx, &mut a, size, "drawing.freezer");
                click(&ctx, &mut a, size, "layout.opening.add_fridge_upper");
            } else {
                click(&ctx, &mut a, size, "drawing.fridge-upper:freezer");
            }
            let id = a.selected.clone();
            let c = a.session.project().cabinet(&id).unwrap().2;
            assert_eq!(
                (c.width, c.mount_height, c.height),
                (l("30"), l("72"), l("36"))
            );
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 1);
            assert!(!a.widget_rects.contains_key("drawing.fridge-upper:freezer"));
            edit(&ctx, &mut a, size, "fridge.gap", "6");
            let c = a.session.project().cabinet(&id).unwrap().2;
            assert_eq!((c.mount_height, c.height), (l("78"), l("30")));
            click(&ctx, &mut a, size, "undo");
            assert_eq!(
                a.session.project().cabinet(&id).unwrap().2.mount_height,
                l("72")
            );
            click(&ctx, &mut a, size, "redo");
            assert_eq!(
                a.session.project().cabinet(&id).unwrap().2.mount_height,
                l("78")
            );
            click(&ctx, &mut a, size, "drawing.freezer");
            click(&ctx, &mut a, size, "layout.opening.inspect_fridge_upper");
            assert_eq!(a.selected, id);
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings,
                vec![o.clone()]
            );
            if cycle < 2 {
                click(&ctx, &mut a, size, "cabinet.delete");
                assert!(a.widget_rects.contains_key("drawing.fridge-upper:freezer"));
            }
        }
        let dir =
            std::env::temp_dir().join(format!("sawdraft-freezer-upper-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("Freezer.cabinet.json");
        a.session.save_as(&path).unwrap();
        assert_eq!(
            sawdraft::persistence::load_project(&path).unwrap(),
            *a.session.project()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn misc_elements_can_be_added_edited_duplicated_deleted_and_reopened() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        for (kind, name, bottom) in [
            (ApplianceKind::Television, "TV", "48"),
            (ApplianceKind::Mirror, "Mirror", "40"),
            (ApplianceKind::Fireplace, "Fireplace", "0"),
            (ApplianceKind::CustomElement, "Custom element", "39 1/2"),
        ] {
            click(&ctx, &mut a, size, "opening.menu");
            click(&ctx, &mut a, size, "opening.misc");
            click(&ctx, &mut a, size, &format!("opening.add.{kind:?}"));
            let text = settle(&ctx, &mut a, size);
            assert!(text.contains("Add miscellaneous element"), "{text}");
            assert!(!a.widget_rects.contains_key("appliance.kind.Dishwasher"));
            edit(&ctx, &mut a, size, "appliance.width", "36");
            edit(&ctx, &mut a, size, "appliance.height", "24");
            edit(&ctx, &mut a, size, "appliance.depth", "8");
            edit(&ctx, &mut a, size, "appliance.offset", "12");
            edit(&ctx, &mut a, size, "appliance.bottom", bottom);
            click(&ctx, &mut a, size, "appliance.add");
            let id = a.selected.clone();
            let text = settle(&ctx, &mut a, size);
            let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
            assert_eq!(
                (o.kind, o.width, o.height, o.depth, o.offset, o.mount_height),
                (kind, l("36"), l("24"), l("8"), l("12"), l(bottom)),
                "{text}"
            );
            assert_eq!(o.name, name);
            assert!(!a.widget_rects.contains_key("opening.advanced"));
            edit(&ctx, &mut a, size, "layout.opening.bottom", "42");
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings[0].mount_height,
                l("42")
            );
            click(&ctx, &mut a, size, "undo");
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings[0].mount_height,
                l(bottom)
            );
            click(&ctx, &mut a, size, "redo");
            click(&ctx, &mut a, size, "layout.opening.duplicate");
            assert_eq!(
                a.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .len(),
                2
            );
            let copy = a.selected.clone();
            assert_ne!(copy, id);
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings[1].kind,
                kind
            );
            let path = std::env::temp_dir().join(format!("misc-ui-{}.cabinet.json", new_id("qa")));
            a.session.save_as(&path).unwrap();
            assert_eq!(
                sawdraft::persistence::load_project(&path).unwrap(),
                *a.session.project()
            );
            std::fs::remove_file(path).unwrap();
            click(&ctx, &mut a, size, "layout.opening.delete");
            assert_eq!(
                a.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .len(),
                1
            );
            click(&ctx, &mut a, size, &format!("drawing.{id}"));
            click(&ctx, &mut a, size, "layout.opening.delete");
            assert!(
                a.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .is_empty()
            );
        }
    }
}

#[test]
fn walls_start_with_room_measurements_and_offer_independent_width_depth_shortcuts() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "setup.room");
        edit(&ctx, &mut a, size, "room.width", "216");
        edit(&ctx, &mut a, size, "room.depth", "150");
        edit(&ctx, &mut a, size, "room.ceiling", "96");
        assert_eq!(a.session.project().rooms[0].runs[0].length, l("120"));
        click(&ctx, &mut a, size, "room.add_wall");
        let id = a.run_id.clone();
        let room = &a.session.project().rooms[0];
        let wall = room.runs.last().unwrap();
        assert_eq!(wall.length, l("216"));
        assert_eq!(wall.ceiling_override, None);
        assert_eq!(wall.effective_ceiling(room.ceiling), l("96"));
        click(&ctx, &mut a, size, "run.use_room_depth");
        assert_eq!(
            a.session.project().rooms[0].runs.last().unwrap().length,
            l("150")
        );
        click(&ctx, &mut a, size, "run.use_room_width");
        assert_eq!(
            a.session.project().rooms[0].runs.last().unwrap().length,
            l("216")
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            a.session.project().rooms[0].runs.last().unwrap().length,
            l("150")
        );
        click(&ctx, &mut a, size, "space.add_wall_direct");
        assert_eq!(
            a.session.project().rooms[0].runs.last().unwrap().length,
            l("216")
        );
        assert_eq!(
            sawdraft::layout::run(a.session.project(), &id)
                .unwrap()
                .1
                .length,
            l("150")
        );
        click(&ctx, &mut a, size, "space.add_options");
        click(&ctx, &mut a, size, "space.add_island_direct");
        assert_eq!(
            a.session.project().rooms[0].runs.last().unwrap().length,
            l("144")
        );
        click(&ctx, &mut a, size, "design.room");
        click(&ctx, &mut a, size, "space.add_room");
        edit(&ctx, &mut a, size, "room.width", "102");
        edit(&ctx, &mut a, size, "room.depth", "84");
        click(&ctx, &mut a, size, "room.add_wall");
        assert_eq!(a.session.project().rooms[1].runs[0].length, l("102"));
        click(&ctx, &mut a, size, "run.use_room_depth");
        assert_eq!(a.session.project().rooms[1].runs[0].length, l("84"));
        assert_eq!(a.session.project().rooms[0].runs[0].length, l("120"));
    }
}

#[test]
fn clicking_a_space_can_launch_misc_and_new_sink_has_six_inch_false_front() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.2");
        click(&ctx, &mut a, size, "insert.misc.Television");
        assert!(settle(&ctx, &mut a, size).contains("Add miscellaneous element"));
        click(&ctx, &mut a, size, "appliance.cancel");
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.Sink");
        click(&ctx, &mut a, size, "insert.add");
        let c = &a.session.project().rooms[0].runs[0].cabinets[0];
        assert_eq!(c.kind, CabinetKind::Sink);
        assert_eq!(c.sections[0].fronts[0].height, Some(l("6")));
        let o = a
            .session
            .design()
            .openings
            .iter()
            .find(|o| o.front_id == c.sections[0].fronts[0].id)
            .unwrap();
        assert_eq!(o.front_height, l("6"));
    }
}

#[test]
fn existing_sink_can_explicitly_use_six_inches_without_automatic_rewriting() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut p = defaults::legacy_project();
        let mut r = Run::new("Sink wall", RunKind::Wall);
        r.id = "wall".into();
        let mut c = Cabinet::preset(CabinetKind::Sink, "Saved sink");
        c.id = "sink".into();
        c.sections[0].fronts[0].height = Some(l("8"));
        let front = c.sections[0].fronts[0].id.clone();
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.sink");
        assert_eq!(
            a.session.project().cabinet("sink").unwrap().2.sections[0].fronts[0].height,
            Some(l("8"))
        );
        click(
            &ctx,
            &mut a,
            size,
            &format!("cabinet.sink_front.{front}.standard"),
        );
        assert_eq!(
            a.session
                .design()
                .openings
                .iter()
                .find(|o| o.front_id == front)
                .unwrap()
                .front_height,
            l("6")
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            a.session.project().cabinet("sink").unwrap().2.sections[0].fronts[0].height,
            Some(l("8"))
        );
    }
}

#[test]
fn double_vanity_adds_once_without_a_proposed_change_review_and_stays_in_elevation() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut p = defaults::legacy_project();
        let mut kitchen = Run::new("Kitchen", RunKind::Wall);
        kitchen.id = "kitchen".into();
        let mut existing = Cabinet::preset(CabinetKind::Base, "Already designed");
        existing.id = "existing".into();
        kitchen.cabinets.push(existing);
        p.rooms[0].runs = vec![kitchen];
        let original = p.rooms[0].clone();
        let mut bath = Room::new("Bathroom");
        bath.id = "bathroom".into();
        let mut wall = Run::new("Vanity wall", RunKind::Wall);
        wall.id = "vanity-wall".into();
        wall.length = l("120");
        bath.runs.push(wall);
        p.rooms.push(bath);
        let mut a = with_project(p);
        let part = a
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == "existing" && p.ready)
            .unwrap()
            .id
            .clone();
        a.session.mark_progress(&part, BuildState::Cut).unwrap();
        let progress = a.session.project().progress.clone();
        click(&ctx, &mut a, size, "design.room");
        click(&ctx, &mut a, size, "room.bathroom");
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.2");
        click(&ctx, &mut a, size, "preset.vanity");
        let text = settle(&ctx, &mut a, size);
        assert!(
            !a.widget_rects.contains_key("preview.apply"),
            "Unexpected proposed-change review: {text}"
        );
        assert!(
            !a.widget_rects.contains_key("insert.cancel"),
            "Insertion dialog remained: {text}"
        );
        assert_eq!(a.workspace, sawdraft::ui::Workspace::Elevation);
        let cabinets = &a.session.project().rooms[1].runs[0].cabinets;
        assert_eq!(cabinets.len(), 3, "{text}");
        assert_eq!(
            cabinets
                .iter()
                .map(|c| (c.kind, c.width, c.offset))
                .collect::<Vec<_>>(),
            vec![
                (CabinetKind::Sink, l("36"), l("0")),
                (CabinetKind::Base, l("36"), l("36")),
                (CabinetKind::Sink, l("36"), l("72"))
            ]
        );
        assert_eq!(a.session.project().rooms[0], original);
        assert_eq!(a.session.project().progress, progress);
        assert!(a.session.project().build_history.is_empty());
        let saved = sawdraft::persistence::parse_project(
            &serde_json::to_string(a.session.project()).unwrap(),
        )
        .unwrap();
        assert_eq!(saved, *a.session.project());
        click(&ctx, &mut a, size, "undo");
        assert!(a.session.project().rooms[1].runs[0].cabinets.is_empty());
        click(&ctx, &mut a, size, "redo");
        assert_eq!(a.session.project().rooms[1].runs[0].cabinets.len(), 3);
    }
}

#[test]
fn double_vanity_failure_is_inline_atomic_and_can_be_retried_without_a_review() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        edit(&ctx, &mut a, size, "design.run_length", "60");
        let before = a.session.project().clone();
        for _ in 0..2 {
            if !a.widget_rects.contains_key("insert.cancel") {
                click(&ctx, &mut a, size, "design.add");
                click(&ctx, &mut a, size, "insert.category.2");
            }
            click(&ctx, &mut a, size, "preset.vanity");
            let text = settle(&ctx, &mut a, size);
            assert_eq!(a.session.project(), &before);
            assert!(
                text.contains("Not enough space for the complete three-cabinet vanity"),
                "{text}"
            );
            assert!(a.widget_rects.contains_key("insert.feedback"));
            assert!(!a.widget_rects.contains_key("preview.apply"));
            let feedback = a.widget_rects["insert.feedback"];
            assert!(feedback.bottom() <= a.widget_rects["insert.cancel"].top());
        }
        click(&ctx, &mut a, size, "insert.cancel");
        edit(&ctx, &mut a, size, "design.run_length", "120");
        for _ in 0..2 {
            click(&ctx, &mut a, size, "design.add");
            click(&ctx, &mut a, size, "insert.category.2");
            click(&ctx, &mut a, size, "preset.vanity");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 3);
            assert!(!a.widget_rects.contains_key("preview.apply"));
            click(&ctx, &mut a, size, "undo");
            assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
        }
    }
}

#[test]
fn stale_double_vanity_dialog_preserves_current_design_and_requires_reopening() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.2");
        let mut next = a.session.project().clone();
        next.name = "Changed while dialog open".into();
        a.session.apply(a.session.preview_project(next)).unwrap();
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "preset.vanity");
        let text = settle(&ctx, &mut a, size);
        assert_eq!(a.session.project(), &before);
        assert!(
            text.contains("The design changed. Cancel and reopen"),
            "{text}"
        );
        assert!(!a.widget_rects.contains_key("preview.apply"));
        click(&ctx, &mut a, size, "insert.cancel");
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.2");
        click(&ctx, &mut a, size, "preset.vanity");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 3);
        assert_eq!(a.session.project().name, "Changed while dialog open");
    }
}

#[test]
fn mirror_can_be_placed_from_upper_empty_space_and_dragged_above_a_vanity() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut p = defaults::legacy_project();
        let mut r = Run::new("Vanity wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = l("120");
        let mut c = Cabinet::preset(CabinetKind::Sink, "Bathroom vanity");
        c.width = l("72");
        c.height = l("35");
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        let g = sawdraft::layout::gaps(a.session.project(), "wall", 0, l("54"), l("54"))[0].clone();
        click(
            &ctx,
            &mut a,
            size,
            &format!("drawing.{}", sawdraft::drawing::gap_id(&g)),
        );
        click(&ctx, &mut a, size, "insert.category.2");
        click(&ctx, &mut a, size, "insert.misc.Mirror");
        edit(&ctx, &mut a, size, "appliance.offset", "6");
        edit(&ctx, &mut a, size, "appliance.bottom", "42");
        click(&ctx, &mut a, size, "appliance.add");
        let id = a.selected.clone();
        let before = sawdraft::layout::appliance(a.session.project(), &id)
            .unwrap()
            .2
            .clone();
        assert_eq!(
            (
                before.kind,
                before.width,
                before.height,
                before.mount_height
            ),
            (ApplianceKind::Mirror, l("24"), l("36"), l("42"))
        );
        settle(&ctx, &mut a, size);
        let rect = a.widget_rects[&format!("drawing.{id}")];
        let start = rect.center();
        let end = start + Vec2::new(rect.width() / 2., 0.);
        frame(
            &ctx,
            &mut a,
            size,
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
        for step in 1..=5 {
            frame(
                &ctx,
                &mut a,
                size,
                vec![Event::PointerMoved(
                    start + (end - start) * (step as f32 / 5.),
                )],
            );
        }
        frame(
            &ctx,
            &mut a,
            size,
            vec![Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        settle(&ctx, &mut a, size);
        let after = sawdraft::layout::appliance(a.session.project(), &id)
            .unwrap()
            .2
            .clone();
        assert!(after.offset > before.offset);
        let mut unchanged = after.clone();
        unchanged.offset = before.offset;
        assert_eq!(unchanged, before);
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            sawdraft::layout::appliance(a.session.project(), &id)
                .unwrap()
                .2,
            &before
        );
        click(&ctx, &mut a, size, "redo");
        assert_eq!(
            sawdraft::layout::appliance(a.session.project(), &id)
                .unwrap()
                .2,
            &after
        );
    }
}

#[test]
fn full_height_unit_is_created_configured_and_reopened_as_separate_boxes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.FullHeight");
        edit(&ctx, &mut a, size, "full.insert.width", "30");
        edit(&ctx, &mut a, size, "full.insert.drawer_height", "6");
        click(&ctx, &mut a, size, "full.insert.drawers.increase");

        click(&ctx, &mut a, size, "insert.add");
        let text = settle(&ctx, &mut a, size);
        assert!(!a.widget_rects.contains_key("insert.cancel"), "{text}");
        assert!(!a.widget_rects.contains_key("preview.apply"), "{text}");
        let id = a.selected.clone();
        let (_, _, g, root) = sawdraft::full_height::group(a.session.project(), &id).unwrap();
        assert_eq!(g.columns[0].modules.len(), 3);
        assert_eq!(root.sections[0].fronts.len(), 4);
        assert_eq!(root.height, l("31 1/2"));
        let front = root.sections[0].fronts[0].id.clone();
        let module_ids = g.columns[0].modules.clone();
        click(&ctx, &mut a, size, "full.individual");
        edit(&ctx, &mut a, size, &format!("full.drawer.{front}"), "10");
        assert_eq!(
            a.session.project().cabinet(&id).unwrap().2.height,
            l("35 1/2")
        );
        click(&ctx, &mut a, size, "full.doors.increase");
        assert_eq!(
            sawdraft::full_height::group(a.session.project(), &id)
                .unwrap()
                .2
                .columns[0]
                .modules
                .len(),
            4
        );
        assert_eq!(
            sawdraft::full_height::group(a.session.project(), &id)
                .unwrap()
                .2
                .columns[0]
                .modules[..3],
            module_ids
        );
        edit(&ctx, &mut a, size, "full.drawer_height", "8");
        assert!(
            a.session.project().cabinet(&id).unwrap().2.sections[0]
                .fronts
                .iter()
                .all(|f| f.height == Some(l("8")))
        );
        click(&ctx, &mut a, size, "full.boxes");
        let upper = sawdraft::full_height::group(a.session.project(), &id)
            .unwrap()
            .2
            .columns[0]
            .modules[1]
            .clone();
        click(&ctx, &mut a, size, &format!("full.inspect.{upper}"));
        assert_eq!(a.cabinet_id.as_deref(), Some(upper.as_str()));
        let path = std::env::temp_dir().join(format!("full-height-{}.cabinet.json", new_id("qa")));
        a.session.save_as(&path).unwrap();
        assert_eq!(
            sawdraft::persistence::load_project(&path).unwrap(),
            *a.session.project()
        );
        std::fs::remove_file(path).unwrap();
        click(&ctx, &mut a, size, "cabinet.delete");
        assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 4);
    }
}
#[test]
fn full_height_bad_measurements_or_insufficient_door_height_stay_in_add_dialog() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.FullHeight");
        edit(&ctx, &mut a, size, "full.insert.drawer_height", "40");
        let text = settle(&ctx, &mut a, size);
        assert!(a.widget_rects.contains_key("insert.feedback"), "{text}");
        click(&ctx, &mut a, size, "insert.add");
        assert_eq!(a.session.project(), &before);
        edit(&ctx, &mut a, size, "full.insert.drawer_height", "bad");
        click(&ctx, &mut a, size, "insert.add");
        assert_eq!(a.session.project(), &before);
        assert!(a.widget_rects.contains_key("insert.cancel"));
        edit(&ctx, &mut a, size, "full.insert.drawer_height", "8");
        click(&ctx, &mut a, size, "insert.add");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 3);
    }
}

#[path = "support/performance_house.rs"]
mod performance_house;
#[test]
fn large_house_add_dialog_reuses_preparation_on_unchanged_frames_and_updates_after_edit() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = with_project(performance_house::house());
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
        let built = a.insertion_preparation_count();
        assert!(built > 0);
        let start = std::time::Instant::now();
        for _ in 0..20 {
            frame(&ctx, &mut a, size, vec![]);
        }
        println!(
            "PERF unchanged modal {}px: {:.2} ms/frame preparations={}",
            size.x,
            start.elapsed().as_secs_f64() * 50.,
            a.insertion_preparation_count() - built
        );
        assert_eq!(a.insertion_preparation_count(), built);
        edit(&ctx, &mut a, size, "insert.width", "27");
        assert!(a.insertion_preparation_count() > built);
        let rebuilt = a.insertion_preparation_count();
        for _ in 0..10 {
            frame(&ctx, &mut a, size, vec![]);
        }
        assert_eq!(a.insertion_preparation_count(), rebuilt);
        click(&ctx, &mut a, size, "insert.add");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 6);
        assert_eq!(
            a.session.project().cabinet(&a.selected).unwrap().2.width,
            l("27")
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 5);
    }
}
#[test]
fn assembly_add_dialog_also_keeps_stable_candidates_between_frames() {
    for choice in ["FullHeight", "Bookcase"] {
        let ctx = egui::Context::default();
        let size = Vec2::new(1000., 700.);
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        if choice == "Bookcase" {
            click(&ctx, &mut a, size, "insert.category.2");
        }
        click(&ctx, &mut a, size, &format!("insert.choice.{choice}"));
        if choice == "Bookcase" {
            assert!(!a.widget_rects.contains_key("insert.misc.TV"));
            assert!(!a.widget_rects.contains_key("insert.more_layouts"));
            click(&ctx, &mut a, size, "insert.choice");
            assert!(a.widget_rects.contains_key("insert.choice.Bookcase"));
            click(&ctx, &mut a, size, "insert.choice");
        }
        let count = a.insertion_preparation_count();
        assert!(count > 0);
        for _ in 0..20 {
            frame(&ctx, &mut a, size, vec![]);
        }
        assert_eq!(a.insertion_preparation_count(), count);
        click(&ctx, &mut a, size, "insert.add");
        assert!(!a.widget_rects.contains_key("insert.cancel"));
        assert!(!a.session.project().rooms[0].runs[0].cabinets.is_empty());
    }
}

#[test]
fn stacked_upper_add_reuses_the_proposal_after_idle_and_width_edits() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        for choice in ["StackedUpperWood", "StackedUpperGlass"] {
            let ctx = egui::Context::default();
            let mut a = with_project(performance_house::house());
            click(&ctx, &mut a, size, "design.add");
            click(&ctx, &mut a, size, "insert.band.upper");
            click(&ctx, &mut a, size, &format!("insert.choice.{choice}"));
            let built = a.insertion_preparation_count();
            for _ in 0..20 {
                frame(&ctx, &mut a, size, vec![]);
            }
            assert_eq!(a.insertion_preparation_count(), built, "{choice}");
            edit(&ctx, &mut a, size, "insert.width", "27");
            assert!(a.insertion_preparation_count() > built);
            let rebuilt = a.insertion_preparation_count();
            for _ in 0..10 {
                frame(&ctx, &mut a, size, vec![]);
            }
            assert_eq!(a.insertion_preparation_count(), rebuilt);
            let preview_ids: std::collections::BTreeSet<_> = a
                .widget_rects
                .keys()
                .filter_map(|key| key.strip_prefix("insert.preview.").map(str::to_owned))
                .collect();
            assert_eq!(preview_ids.len(), 2);
            click(&ctx, &mut a, size, "insert.add");
            let run = &a.session.project().rooms[0].runs[0];
            let boxes: Vec<_> = run
                .cabinets
                .iter()
                .filter(|c| c.kind == CabinetKind::Upper)
                .collect();
            assert_eq!(boxes.len(), 2);
            assert_eq!(
                boxes
                    .iter()
                    .map(|c| c.id.clone())
                    .collect::<std::collections::BTreeSet<_>>(),
                preview_ids
            );
            assert!(boxes.iter().all(|c| c.width == l("27")));
            assert_eq!(boxes[0].stack_group, boxes[1].stack_group);
            let top = boxes.iter().find(|c| c.square_top_doors).unwrap();
            assert_eq!(
                top.sections[0].fronts[0].infill,
                if choice == "StackedUpperGlass" {
                    DoorInfill::Glass
                } else {
                    DoorInfill::Wood
                }
            );
            click(&ctx, &mut a, size, "undo");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 5);
        }
    }
}

#[test]
fn island_front_can_be_built_once_and_copied_from_visible_controls_with_no_half_inch_shift() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "space.add_options");
        click(&ctx, &mut a, size, "space.add_island_direct");
        edit(&ctx, &mut a, size, "design.run_length", "90");
        assert_eq!(
            sawdraft::layout::run(a.session.project(), &a.run_id)
                .unwrap()
                .1
                .fitting_allowance,
            l("0")
        );
        for _ in 0..3 {
            click(&ctx, &mut a, size, "design.add");
            click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
            edit(&ctx, &mut a, size, "insert.width", "30");
            click(&ctx, &mut a, size, "insert.add");
        }
        assert!(a.widget_rects.contains_key("run.opposing"));
        click(&ctx, &mut a, size, "run.opposing");
        let r = sawdraft::layout::run(a.session.project(), &a.run_id)
            .unwrap()
            .1;
        assert_eq!(r.cabinets.len(), 6);
        assert!(sawdraft::layout::island_back_matches(r));
        assert!(r.cabinets.iter().all(|c| c.width == l("30")));
        click(&ctx, &mut a, size, "island.view.top");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Back matches front"), "{text}");
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            sawdraft::layout::run(a.session.project(), &a.run_id)
                .unwrap()
                .1
                .cabinets
                .len(),
            3
        );
        click(&ctx, &mut a, size, "redo");
        assert!(sawdraft::layout::island_back_matches(
            sawdraft::layout::run(a.session.project(), &a.run_id)
                .unwrap()
                .1
        ));
    }
}
#[test]
fn washer_and_dryer_can_be_added_from_the_picker_and_empty_space_at_both_sizes() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "opening.menu");
        click(&ctx, &mut a, size, "opening.add.appliance");
        click(&ctx, &mut a, size, "appliance.kind");
        click(&ctx, &mut a, size, "appliance.kind.Washer");
        click(&ctx, &mut a, size, "appliance.add");
        assert_eq!(
            a.session.project().rooms[0].runs[0].appliance_openings[0].kind,
            ApplianceKind::Washer
        );
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.1");
        assert!(a.widget_rects.contains_key("insert.choice.Washer"));
        click(&ctx, &mut a, size, "insert.choice.Dryer");
        click(&ctx, &mut a, size, "insert.add");
        let r = &a.session.project().rooms[0].runs[0];
        assert_eq!(r.appliance_openings.len(), 2);
        assert_eq!(r.appliance_openings[1].kind, ApplianceKind::Dryer);
        assert_eq!(r.appliance_openings[1].offset, l("27"));
        edit(&ctx, &mut a, size, "layout.opening.width", "28");
        click(&ctx, &mut a, size, "layout.opening.duplicate");
        assert_eq!(
            a.session.project().rooms[0].runs[0]
                .appliance_openings
                .len(),
            3
        );
        click(&ctx, &mut a, size, "layout.opening.delete");
        assert_eq!(
            a.session.project().rooms[0].runs[0]
                .appliance_openings
                .len(),
            2
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            a.session.project().rooms[0].runs[0]
                .appliance_openings
                .len(),
            3
        );
        assert_eq!(
            sawdraft::persistence::parse_project(
                &serde_json::to_string(a.session.project()).unwrap()
            )
            .unwrap(),
            *a.session.project()
        );
    }
}

#[path = "support/welcome_creation.rs"]
mod creation_support;

fn wait_new_form(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !a.widget_rects.contains_key("new.create") {
        frame(ctx, a, size, vec![]);
        assert!(
            std::time::Instant::now() < deadline,
            "New did not reach named form"
        );
        std::thread::yield_now();
    }
}
fn create_named(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, folder: &std::path::Path) {
    wait_new_form(ctx, a, size);
    edit(ctx, a, size, "new.name", "New design");
    edit(ctx, a, size, "new.folder", folder.to_str().unwrap());
    click(ctx, a, size, "new.create");
    assert_eq!(
        a.session.path.as_ref(),
        Some(&folder.join("New design.cabinet"))
    );
    assert_eq!(
        sawdraft::persistence::load_project(a.session.path.as_ref().unwrap()).unwrap(),
        *a.session.project()
    );
}

#[test]
fn microwave_upper_can_be_added_and_its_opening_edited_without_losing_the_divider() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.band.upper");
        click(&ctx, &mut a, size, "insert.choice.MicrowaveUpper");
        edit(&ctx, &mut a, size, "insert.cabinet_depth", "22");
        edit(&ctx, &mut a, size, "insert.open_compartment", "18");
        click(&ctx, &mut a, size, "insert.add");
        let c = a.session.project().rooms[0].runs[0].cabinets[0].clone();
        let f = a.session.project().profile(&c).unwrap().frame_width;
        assert_eq!(c.kind, CabinetKind::Upper);
        assert_eq!(c.depth, l("22"));
        assert_eq!(c.sections[0].shelves[0].depth, l("20"));
        assert_eq!(c.sections[0].shelves[0].elevation, f + l("18"));
        assert_eq!(c.sections[0].fronts[0].kind, FrontKind::DoorPair);
        assert_eq!(c.sections[0].fronts[1].kind, FrontKind::Open);
        edit(&ctx, &mut a, size, "cabinet.open_compartment", "19");
        let updated = a.session.project().cabinet(&c.id).unwrap().2;
        assert_eq!(updated.sections[0].shelves[0].elevation, f + l("19"));
        assert_eq!(
            updated.sections[0].shelves[0].id,
            c.sections[0].shelves[0].id
        );
        click(&ctx, &mut a, size, "undo");
        assert_eq!(
            a.session.project().cabinet(&c.id).unwrap().2.sections[0].fronts[1].opening_height,
            Some(l("18"))
        );
    }
}
