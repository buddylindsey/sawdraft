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
fn frame(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let modifiers = events
        .iter()
        .rev()
        .find_map(|e| match e {
            Event::Key { modifiers, .. } => Some(*modifiers),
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
        let viewport = if key.starts_with("setup.") || key.starts_with("material.") {
            a.widget_rects.get("setup.viewport")
        } else if key.starts_with("insert.choice.") {
            a.widget_rects.get("insert.choices_viewport")
        } else if key.starts_with("insert.")
            && !matches!(key, "insert.add" | "insert.cancel" | "insert.choice")
        {
            a.widget_rects.get("insert.viewport")
        } else if (key.starts_with("cabinet.")
            || key.starts_with("construction.")
            || key.starts_with("drawer.")
                && !key.contains(".option.")
                && !key.ends_with(".inherit")
            || key.starts_with("wall.")
            || key.starts_with("run.")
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
            || key.starts_with("layout.alignment."))
            && !matches!(key, "cabinet.delete" | "cabinet.duplicate")
        {
            a.widget_rects.get("details.viewport")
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
                Event::PointerMoved(egui::pos2(view.left() + 5., view.center().y)),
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
        "{key} outside screen"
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
    click(ctx, a, size, "insert.choice");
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
        assert_eq!(text.lines().filter(|s| *s == "Width").count(), 1, "{text}");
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
        click(&ctx, &mut a, size, "setup.materials");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("visual preview") && text.contains("Material name / species"));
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
        edit(&ctx, &mut a, size, "material.ply34.name", "Walnut plywood");
        assert_eq!(
            a.session.project().material("ply34").unwrap().name,
            "Walnut plywood"
        );
        assert_eq!(a.session.project().rooms, before.rooms);
        click(&ctx, &mut a, size, "setup.tab.2");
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
    click(&ctx, &mut a, size, "insert.edit_fitting");
    assert!(a.widget_rects.contains_key("run.allowance"));
    edit(&ctx, &mut a, size, "run.allowance", "1");
    assert_eq!(
        a.session.project().rooms[1].runs[0].fitting_allowance,
        l("1")
    );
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
        assert!(!a.widget_rects.contains_key("insert.category.1"));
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
        click(&ctx, &mut a, size, &format!("part.{}", part.id));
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
        click(&ctx, &mut a, size, "project.details");
        edit(&ctx, &mut a, size, "project.name", "Laundry cabinets");
        click(&ctx, &mut a, size, "project.info.close");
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
        assert!(text.contains("Walls & islands in this room"));
        assert!(text.contains("Work island"));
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
    assert!(settle(&ctx, &mut a, size).contains("Add a wall or island"));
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
        "space.add_island_direct",
        "setup.room",
        "setup.materials",
    ] {
        assert!(
            (a.widget_rects[key].center().y - y).abs() < 3.,
            "{key} wrapped below room navigation"
        );
    }
    assert_eq!(a.session.project(), &before);
}

#[test]
fn save_menu_shows_current_file_folder_and_save_as_without_changing_the_design() {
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
        click(&ctx, &mut a, size, "save.menu");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains(path.file_name().unwrap().to_str().unwrap()));
        assert!(
            text.contains("Folder:")
                && text.contains("Save As")
                && text.contains("Copy file location")
        );
        assert_eq!(a.session.project(), &before);
        assert!(a.widget_rects["save.menu"].right() <= size.x);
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
fn keeping_saved_project_retires_recovery_and_does_not_prompt_again() {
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
    click(&ctx, &mut a, size, "recovery.ignore");
    assert!(!sawdraft::persistence::recovery_path(&path).exists());
    assert_eq!(a.session.project(), &p);
    let mut reopened = DesignerApp::new(p.clone(), Some(path.clone()));
    settle(&ctx, &mut reopened, size);
    assert!(!reopened.widget_rects.contains_key("recovery.restore"));
    std::fs::remove_file(path).unwrap();
}
#[test]
fn discard_and_new_do_not_bring_back_the_outgoing_recovery() {
    let size = Vec2::new(1000., 700.);
    let ctx = egui::Context::default();
    let mut a = app();
    let path = std::env::temp_dir().join(format!("sawdraft-new-{}.json", uuid::Uuid::new_v4()));
    a.session.save_as(&path).unwrap();
    settle(&ctx, &mut a, size);
    edit(&ctx, &mut a, size, "design.run_length", "108");
    a.session.save_recovery().unwrap();
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "new");
    click(&ctx, &mut a, size, "unsaved.cancel");
    assert!(sawdraft::persistence::recovery_path(&path).exists());
    click(&ctx, &mut a, size, "file.menu");
    click(&ctx, &mut a, size, "new");
    click(&ctx, &mut a, size, "unsaved.discard");
    assert!(!a.widget_rects.contains_key("recovery.restore"));
    assert!(!sawdraft::persistence::recovery_path(&path).exists());
    assert!(a.session.path.is_none());
    assert!(a.session.project().rooms[0].runs.is_empty());
    std::fs::remove_file(path).unwrap();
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
    assert!(a.widget_rects.contains_key("unsaved.save"));
    click(&ctx, &mut a, size, "unsaved.save");
    assert_eq!(a.session.project(), &before);
    assert_eq!(sawdraft::persistence::load_project(&path).unwrap(), before);
    assert!(a.widget_rects.contains_key("unsaved.cancel"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn recovery_choice_explains_why_which_changes_and_each_choice_at_both_sizes() {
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
        let mut a = DesignerApp::new(saved.clone(), Some(path.clone()));
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Why this appeared") && text.contains("30 seconds"));
        assert!(text.contains("Kitchen wall length: 120 in → 108 in"));
        for key in ["recovery.restore", "recovery.ignore", "recovery.later"] {
            assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(a.widget_rects[key]));
        }
        assert_eq!(a.session.project(), &saved);
        assert_eq!(sawdraft::persistence::load_project(&path).unwrap(), saved);
        click(&ctx, &mut a, size, "recovery.later");
        assert!(sawdraft::persistence::recovery_path(&path).exists());
        assert_eq!(a.session.project(), &saved);
        std::fs::remove_file(sawdraft::persistence::recovery_path(&path)).unwrap();
        std::fs::remove_file(path).unwrap();
    }
}
