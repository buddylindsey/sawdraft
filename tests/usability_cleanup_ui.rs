#![cfg(feature = "gui")]
use cabinet_designer::{defaults, measure::Length, model::*, ui::DesignerApp};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn app() -> DesignerApp {
    let mut p = defaults::empty_project();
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
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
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
        } else if key.starts_with("cabinet.")
            && !matches!(key, "cabinet.delete" | "cabinet.duplicate")
        {
            a.widget_rects.get("details.viewport")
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
        assert_eq!(a.session.project.cabinet(&id).unwrap().2.width, l("30"));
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
        let before = a.session.project.clone();
        click(&ctx, &mut a, size, "destination.Plans");
        click(&ctx, &mut a, size, "destination.Shopping");
        click(&ctx, &mut a, size, "destination.Design");
        assert_eq!(a.session.project, before);
        click(&ctx, &mut a, size, "cabinet.delete");
        assert!(a.session.project.cabinet(&id).is_none());
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice");
        click(&ctx, &mut a, size, "insert.category.1");
        assert!(a.widget_rects.contains_key("insert.choice.Dishwasher"));
        assert!(!a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        edit(&ctx, &mut a, size, "insert.width", "24");
        click(&ctx, &mut a, size, "insert.add");
        let r = &a.session.project.rooms[0].runs[0];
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
        let before = a.session.project.clone();
        click(&ctx, &mut a, size, "setup.materials");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("visual preview") && text.contains("Material name / species"));
        assert_eq!(a.session.project, before);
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
        assert!(a.session.project.cabinet(&id).is_some());
        edit(&ctx, &mut a, size, "material.ply34.name", "Walnut plywood");
        assert_eq!(
            a.session.project.material("ply34").unwrap().name,
            "Walnut plywood"
        );
        assert_eq!(a.session.project.rooms, before.rooms);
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
    click(&ctx, &mut a, size, "setup.room");
    click(&ctx, &mut a, size, "space.add_room");
    assert_eq!(a.session.project.rooms.len(), 2);
    let text = settle(&ctx, &mut a, size);
    assert!(
        text.contains("Room setup")
            && !text.contains("in Layout")
            && !text.contains("Source specification")
    );
    click(&ctx, &mut a, size, "setup.room");
    click(&ctx, &mut a, size, "space.add_run");
    edit(&ctx, &mut a, size, "design.run_length", "120");
    click(&ctx, &mut a, size, "design.add");
    click(&ctx, &mut a, size, "insert.edit_fitting");
    assert!(a.widget_rects.contains_key("run.allowance"));
    edit(&ctx, &mut a, size, "run.allowance", "1");
    assert_eq!(a.session.project.rooms[1].runs[0].fitting_allowance, l("1"));
}

#[test]
fn choosing_a_shared_construction_method_replaces_a_local_override() {
    let size = Vec2::new(1600., 1000.);
    let ctx = egui::Context::default();
    let mut a = app();
    let mut alternative = a.session.project.profiles[0].clone();
    alternative.id = "alternate".into();
    alternative.name = "Alternate frame".into();
    a.session.project.profiles.push(alternative);
    let id = add_drawers(&ctx, &mut a, size);
    let mut local = a.session.project.profiles[0].clone();
    local.name = "Local frame".into();
    local.frame_width = l("2");
    a.session.project.cabinet_mut(&id).unwrap().profile_override = Some(local);
    click(&ctx, &mut a, size, "cabinet.construction");
    click(&ctx, &mut a, size, "cabinet.profile");
    click(&ctx, &mut a, size, "cabinet.profile.alternate");
    let c = a.session.project.cabinet(&id).unwrap().2;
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
        let before = a.session.project.clone();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice");
        click(&ctx, &mut a, size, "insert.category.1");
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        click(&ctx, &mut a, size, "insert.band.upper");
        click(&ctx, &mut a, size, "insert.choice");
        assert!(a.widget_rects.contains_key("insert.choice.Upper"));
        assert!(!a.widget_rects.contains_key("insert.category.1"));
        assert!(!a.widget_rects.contains_key("insert.choice.Dishwasher"));
        assert_eq!(a.session.project, before);
        click(&ctx, &mut a, size, "insert.choice.Upper");
        click(&ctx, &mut a, size, "insert.add");
        let run = &a.session.project.rooms[0].runs[0];
        assert!(run.appliance_openings.is_empty());
        assert_eq!(run.cabinets[0].kind, CabinetKind::Upper);
        assert_eq!(run.cabinets[0].mount_height, l("54"));
    }
}
