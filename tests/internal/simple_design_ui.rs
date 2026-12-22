#![cfg(feature = "gui")]
use crate::{
    defaults, layout,
    measure::Length,
    model::*,
    ui::{DesignerApp, Destination},
};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
fn l(value: &str) -> Length {
    value.parse().unwrap()
}
fn fixture() -> DesignerApp {
    let mut p = defaults::empty_project();
    p.name = "My house".into();
    let mut run = Run::new("Sink wall", RunKind::Wall);
    run.id = "run".into();
    run.length = l("144");
    run.fitting_allowance = Length::ZERO;
    for (id, offset, width) in [("a", "0", "30"), ("b", "30", "36"), ("c", "66", "30")] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.offset = l(offset);
        c.width = l(width);
        run.cabinets.push(c);
    }
    let mut second = Run::new("Other wall", RunKind::Wall);
    second.y = l("60");
    p.rooms[0].runs = vec![run, second];
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("reset-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    app
}
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>, size: Vec2) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn text(s: &egui::Shape, out: &mut String) {
        match s {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.job.text.as_str());
                out.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    text(s, out)
                }
            }
            _ => {}
        }
    }
    let mut result = String::new();
    for shape in output.shapes {
        text(&shape.shape, &mut result);
    }
    result
}
fn step(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
    frame(ctx, app, events, Vec2::new(1600., 1000.));
}
fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    if key.starts_with("insert.")
        && !matches!(key, "insert.add" | "insert.cancel" | "insert.choice")
        && !key.starts_with("insert.choice.")
        && !key.starts_with("insert.category.")
    {
        for _ in 0..16 {
            for _ in 0..3 {
                step(ctx, app, vec![]);
            }
            let (Some(target), Some(view)) = (
                app.widget_rects.get(key).copied(),
                app.widget_rects.get("insert.viewport").copied(),
            ) else {
                break;
            };
            if view.contains(target.center()) {
                break;
            }
            step(
                ctx,
                app,
                vec![
                    Event::PointerMoved(egui::pos2(view.left() + 5., view.center().y)),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y > view.bottom() {
                                -180.
                            } else {
                                180.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..18 {
                step(ctx, app, vec![]);
            }
        }
        for _ in 0..18 {
            step(ctx, app, vec![]);
        }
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

    for _ in 0..3 {
        step(ctx, app, vec![]);
    }
    if (key.starts_with("cabinet.") || key.starts_with("upper.") || key.starts_with("fridge."))
        && !matches!(key, "cabinet.duplicate" | "cabinet.delete")
        && !egui::Popup::is_any_open(ctx)
    {
        for _ in 0..20 {
            let (Some(target), Some(view)) = (
                app.widget_rects.get(key).copied(),
                app.widget_rects.get("details.viewport").copied(),
            ) else {
                break;
            };
            if view.contains(target.center()) {
                break;
            }
            step(
                ctx,
                app,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y > view.bottom() {
                                -140.
                            } else {
                                140.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..5 {
                step(ctx, app, vec![]);
            }
        }
    }
    let p = app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing {key}; {:?}", app.widget_rects.keys()))
        .center();
    click_at(ctx, app, p);
}
fn click_at(ctx: &egui::Context, app: &mut DesignerApp, p: Pos2) {
    for pressed in [true, false] {
        step(
            ctx,
            app,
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
    step(ctx, app, vec![]);
}
fn edit(ctx: &egui::Context, app: &mut DesignerApp, key: &str, value: &str) {
    click(ctx, app, key);
    step(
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
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    step(ctx, app, vec![]);
}
#[test]
fn three_tabs_are_pure_and_the_primary_screen_has_no_management_setup() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    let before = app.session.project.clone();
    for (key, destination) in [
        ("Shopping", Destination::Shopping),
        ("Plans", Destination::Plans),
        ("Design", Destination::Design),
    ] {
        click(&ctx, &mut app, &format!("destination.{key}"));
        assert_eq!(app.destination, destination);
        assert_eq!(app.session.project, before);
        assert!(!app.widget_rects.contains_key("destination.Progress"));
        assert!(
            !app.widget_rects
                .keys()
                .any(|k| k.starts_with("supply.record.") || k.starts_with("workshop.progress."))
        );
    }
    assert!(app.widget_rects["drawing.canvas"].width() > 1000.);
    assert!(app.widget_rects.contains_key("design.ceiling"));
    let text = frame(&ctx, &mut app, vec![], Vec2::new(1000., 700.));
    assert!(!text.contains("First use of widget ID"));
    assert!(app.widget_rects["drawing.canvas"].height() > 350.);
    assert!(app.widget_rects["destination.Shopping"].right() <= 1000.);
    assert!(app.widget_rects["file.menu"].right() <= 1000.);
    assert!(!app.widget_rects.contains_key("save"));
    assert!(!app.widget_rects.contains_key("save.menu"));
}
#[test]
fn repeated_front_click_keeps_whole_cabinet_then_deletion_and_refill_use_the_actual_gap() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    let front = app.session.project.cabinet("b").unwrap().2.sections[0].fronts[0]
        .id
        .clone();
    click(&ctx, &mut app, &format!("drawing.{front}"));
    click(&ctx, &mut app, &format!("drawing.{front}"));
    assert_eq!(app.selected, "b");
    assert!(app.widget_rects.contains_key("cabinet.width"));
    let neighbor = app.session.project.cabinet("c").unwrap().2.clone();
    click(&ctx, &mut app, "cabinet.delete");
    assert!(app.session.project.cabinet("b").is_none());
    assert_eq!(app.session.project.cabinet("c").unwrap().2, &neighbor);
    let gap = layout::gaps(&app.session.project, "run", 0, Length::ZERO, l("36"))
        .into_iter()
        .find(|g| g.start == l("30"))
        .unwrap();
    assert_eq!(gap.end, l("66"));
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", crate::drawing::gap_id(&gap)),
    );
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    edit(&ctx, &mut app, "insert.width", "30");
    click(&ctx, &mut app, "insert.add");
    let inserted = app
        .session
        .project
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(inserted.offset, l("30"));
    assert_eq!(inserted.width, l("30"));
    assert_eq!(app.session.project.cabinet("c").unwrap().2, &neighbor);
    assert!(
        layout::gaps(&app.session.project, "run", 0, Length::ZERO, l("36"))
            .iter()
            .any(|g| g.start == l("60") && g.end == l("66"))
    );
}
#[test]
fn ceiling_is_local_and_invalid_text_leaves_geometry_accepted() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    edit(&ctx, &mut app, "design.ceiling", "8 ft");
    let room = &app.session.project.rooms[0];
    assert_eq!(room.runs[0].effective_ceiling(room.ceiling), l("96"));
    assert_eq!(room.runs[1].effective_ceiling(room.ceiling), l("108"));
    let before = app.session.project.clone();
    edit(&ctx, &mut app, "design.ceiling", "garbage");
    assert_eq!(app.session.project, before);
    assert!(app.widget_rects.contains_key("error.design.ceiling"));
}
#[test]
fn a_window_added_in_the_simple_flow_keeps_bases_below_usable_and_can_be_edited() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "opening.menu");
    click(&ctx, &mut app, "opening.add.window");
    edit(&ctx, &mut app, "wall.offset", "30");
    edit(&ctx, &mut app, "wall.width", "36");
    click(&ctx, &mut app, "wall.add");
    let opening = app.session.project.rooms[0].obstacles[0].clone();
    assert_eq!(opening.kind, ObstacleKind::Window);
    assert_eq!(opening.z, l("42"));
    assert_eq!(opening.width, l("36"));
    assert_eq!(app.session.project.cabinet("b").unwrap().2.offset, l("30"));
    edit(&ctx, &mut app, "wall.sill", "44");
    assert_eq!(app.session.project.rooms[0].obstacles[0].z, l("44"));
    click(&ctx, &mut app, "wall.delete");
    assert!(app.session.project.rooms[0].obstacles.is_empty());
}
#[test]
fn actual_drag_reorders_and_undo_restores_identical_cabinets() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    let before = app.session.project.clone();
    let start = app.widget_rects["drawing.a"].center();
    let scale = app.widget_rects["drawing.a"].width() / 30.;
    let end = start + Vec2::new(36. * scale, 0.);
    step(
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
    for fraction in [0.1, 0.4, 0.7, 1.] {
        step(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(start + (end - start) * fraction)],
        );
    }
    step(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(end),
            Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    step(&ctx, &mut app, vec![]);
    assert_eq!(app.session.project.cabinet("b").unwrap().2.offset, l("0"));
    assert_eq!(app.session.project.cabinet("a").unwrap().2.offset, l("36"));
    assert_eq!(app.session.project.cabinet("c").unwrap().2.offset, l("66"));
    click(&ctx, &mut app, "undo");
    assert_eq!(app.session.project.rooms, before.rooms);
}

#[test]
fn free_drag_commits_an_exact_quarter_inch_offset_and_escape_preserves_the_layout() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.project.rooms[0].runs[0]
        .cabinets
        .retain(|c| c.id == "a");
    app.set_view_for_capture("elevation");
    for _ in 0..8 {
        step(&ctx, &mut app, vec![]);
    }
    let rect = app.widget_rects["drawing.a"];
    let start = rect.center();
    let end = start + Vec2::new(rect.width() / 30. * 7.25, 0.);
    step(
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
    step(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    step(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    step(&ctx, &mut app, vec![]);
    assert_eq!(
        app.session.project.cabinet("a").unwrap().2.offset,
        l("7 1/4")
    );
    let before = app.session.project.clone();
    let rect = app.widget_rects["drawing.a"];
    let start = rect.center();
    let end = start + Vec2::new(40., 0.);
    step(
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
    step(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    step(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    step(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(app.session.project, before);
}

#[test]
fn upper_and_lower_empty_areas_have_distinct_targets_and_small_screen_actions_stay_visible() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.project.rooms[0].runs[0].cabinets.clear();
    step(&ctx, &mut app, vec![]);
    let run = &app.session.project.rooms[0].runs[0];
    let lower = layout::gaps(
        &app.session.project,
        &run.id,
        0,
        Length::ZERO,
        run.counter_height,
    )[0]
    .clone();
    let upper = layout::gaps(
        &app.session.project,
        &run.id,
        0,
        run.counter_height + run.upper_gap,
        run.effective_ceiling(app.session.project.rooms[0].ceiling)
            - run.counter_height
            - run.upper_gap,
    )[0]
    .clone();
    assert_ne!(
        crate::drawing::gap_id(&lower),
        crate::drawing::gap_id(&upper)
    );
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", crate::drawing::gap_id(&upper)),
    );
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Upper");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(
        app.session
            .project
            .cabinet(app.cabinet_id.as_ref().unwrap())
            .unwrap()
            .2
            .kind,
        CabinetKind::Upper
    );
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![], Vec2::new(1000., 700.));
    }
    assert!(app.widget_rects["cabinet.delete"].bottom() < 680.);
    assert!(app.widget_rects["drawing.canvas"].width() > 500.);
}

#[test]
fn fresh_project_reaches_its_first_cabinet_without_opening_a_navigator_or_needing_fit() {
    let mut project = defaults::empty_project();
    project.rooms.clear();
    let mut app = DesignerApp::new(
        project,
        Some(std::env::temp_dir().join(format!("fresh-simple-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    let ctx = egui::Context::default();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "design.room");
    click(&ctx, &mut app, "space.add_room");
    click(&ctx, &mut app, "space.add_wall_direct");
    assert!(
        !app.widget_rects.keys().any(|k| k.starts_with("tree.")),
        "Fresh setup must retain the simple canvas instead of opening a permanent rail"
    );
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    click(&ctx, &mut app, "insert.add");
    let cabinet = app.cabinet_id.as_ref().unwrap();
    let bounds = app.widget_rects[&format!("drawing.{cabinet}")];
    let canvas = app.widget_rects["drawing.canvas"];
    assert!(canvas.intersects(bounds));
    assert!(bounds.width() > 60. && bounds.width() < canvas.width());
    assert!(!app.widget_rects.keys().any(|k| k.starts_with("tree.")));
}

#[test]
fn choosing_a_window_from_empty_space_replaces_the_insertion_modal() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    let gap = layout::gaps(&app.session.project, "run", 0, Length::ZERO, l("34 1/2"))
        .pop()
        .unwrap();
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", crate::drawing::gap_id(&gap)),
    );
    click(&ctx, &mut app, "insert.category.2");
    click(&ctx, &mut app, "insert.wall.window");
    assert!(
        !app.widget_rects.contains_key("insert.choice"),
        "Only the wall-opening editor should remain active"
    );
    assert!(app.widget_rects.contains_key("wall.width"));
    click(&ctx, &mut app, "wall.add");
    assert_eq!(app.session.project.rooms[0].obstacles.len(), 1);
}

#[test]
fn a_thirty_five_inch_sill_preserves_the_clickable_opening_for_thirty_four_and_a_half_inch_bases() {
    let ctx = egui::Context::default();
    let mut p = fixture().session.project.clone();
    p.rooms[0].runs[0].cabinets.clear();
    p.rooms[0].runs[0].length = l("72");
    p.rooms[0].runs[0].external_top_thickness = l("1 1/2");
    p = layout::add_wall_opening(
        &p,
        "run",
        0,
        ObstacleKind::Window,
        "Low sill",
        Length::ZERO,
        l("72"),
        l("36"),
        l("35"),
    )
    .unwrap();
    let gap = layout::gaps(&p, "run", 0, Length::ZERO, l("34 1/2"))[0].clone();
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("sill-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    step(&ctx, &mut app, vec![]);
    click(
        &ctx,
        &mut app,
        &format!("drawing.{}", crate::drawing::gap_id(&gap)),
    );
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    click(&ctx, &mut app, "insert.add");
    let cabinet = app
        .session
        .project
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(cabinet.height, l("34 1/2"));
    assert!(layout::conflicts(&app.session.project, "run").is_empty());
}

#[test]
fn a_120_inch_run_centers_15_and_21_inch_appliance_guides_without_overlapping_or_editing() {
    let source = crate::persistence::parse_project(include_str!(
        "../../examples/layout-refinements.cabinet.json"
    ))
    .unwrap();
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        let run = &mut app.session.project.rooms[0].runs[0];
        run.length = l("120");
        run.cabinets.clear();
        run.appliance_openings.clear();
        for (id, offset, width) in [("appliance15", "0", "15"), ("appliance21", "15", "21")] {
            let mut opening = source.rooms[0].runs[0].appliance_openings[0].clone();
            opening.id = id.into();
            opening.name = id.into();
            opening.offset = l(offset);
            opening.width = l(width);
            run.appliance_openings.push(opening);
        }
        app.cabinet_id = None;
        app.selected = "run".into();
        app.session.design = crate::application::calculate_safely(&app.session.project);
        let before = app.session.project.clone();
        for _ in 0..4 {
            frame(&ctx, &mut app, vec![], size);
        }
        let guide15 = app.widget_rects["dimension.width.appliance15"];
        let guide21 = app.widget_rects["dimension.width.appliance21"];
        let drawing15 = app.widget_rects["drawing.appliance15"];
        let drawing21 = app.widget_rects["drawing.appliance21"];
        assert!(!guide15.expand(2.).intersects(guide21));
        assert!((guide15.center().x - drawing15.center().x).abs() < 0.1);
        assert!((guide21.center().x - drawing21.center().x).abs() < 0.1);
        let canvas = app.widget_rects["drawing.canvas"];
        for guide in [
            guide15,
            guide21,
            app.widget_rects["dimension.run"],
            app.widget_rects["dimension.ceiling"],
        ] {
            assert!(
                canvas.contains_rect(guide),
                "Size guide must stay in the canvas at {size:?}: {guide:?}"
            );
        }
        let expected_center = drawing15.left() + drawing15.width() / 15. * 60.;
        assert!((app.widget_rects["dimension.run"].center().x - expected_center).abs() < 0.1);
        assert_eq!(app.session.project, before);
    }
}

fn measured_empty_app() -> DesignerApp {
    let mut p = fixture().session.project;
    p.rooms[0].runs[0].length = l("120");
    p.rooms[0].runs[0].cabinets.clear();
    p.rooms[0].runs.truncate(1);
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("planning-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    app
}
fn visible_click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    if matches!(
        key,
        "bookcase.add_above" | "appliance.add_cooktop" | "cabinet.stack"
    ) && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "cabinet.add_above");
    }

    for _ in 0..12 {
        for _ in 0..3 {
            step(ctx, app, vec![]);
        }
        let target = app.widget_rects[key];
        let viewport = app
            .widget_rects
            .get("insert.viewport")
            .or_else(|| app.widget_rects.get("details.viewport"))
            .copied();
        let Some(viewport) = viewport else {
            break;
        };
        if viewport.contains(target.center()) {
            break;
        }
        let delta = if target.center().y > viewport.bottom() {
            -180.
        } else {
            180.
        };
        step(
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
    }
    click(ctx, app, key);
}
#[test]
fn the_add_flow_builds_two_drawers_then_a_tall_front_trash_tray_with_undo() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    step(&ctx, &mut app, vec![]);
    for (choice, width, count) in [("TwoDrawers", "30", 2), ("OneDrawer", "18", 1)] {
        click(&ctx, &mut app, "design.add");
        click(&ctx, &mut app, "insert.choice");
        click(&ctx, &mut app, &format!("insert.choice.{choice}"));
        edit(&ctx, &mut app, "insert.width", width);
        click(&ctx, &mut app, "insert.add");
        let cab = app
            .session
            .project
            .cabinet(app.cabinet_id.as_ref().unwrap())
            .unwrap()
            .2;
        assert_eq!(cab.sections[0].fronts.len(), count);
        assert_eq!(cab.width, l(width));
        if count == 1 {
            assert_eq!(cab.sections[0].fronts[0].drawer_height, Some(l("6")));
        }
        assert_eq!(
            app.session
                .design
                .parts
                .iter()
                .filter(|p| p.cabinet_id == cab.id && p.role == "drawer-side")
                .count(),
            count * 2
        );
    }
    click(&ctx, &mut app, "undo");
    assert_eq!(app.session.project.rooms[0].runs[0].cabinets.len(), 1);
}
#[test]
fn ordinary_upper_controls_create_two_boxes_and_keep_glass_top_doors_square_after_width_edits() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.band.upper");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.StackedUpperGlass");
    edit(&ctx, &mut app, "insert.width", "30");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(app.session.project.rooms[0].runs[0].cabinets.len(), 2);
    let top = app.session.project.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.square_top_doors)
        .unwrap();
    let id = top.id.clone();
    assert_eq!(top.sections[0].fronts[0].infill, DoorInfill::Glass);
    click(&ctx, &mut app, &format!("drawing.{id}"));
    edit(&ctx, &mut app, "cabinet.width", "36");
    let top = app.session.project.cabinet(&id).unwrap().2;
    let opening = app
        .session
        .design
        .openings
        .iter()
        .find(|o| o.cabinet_id == id)
        .unwrap();
    assert_eq!(opening.front_height, (opening.front_width - l("1/8")) / 2);
    assert_eq!(top.width, l("36"));
    assert!(
        app.session.project.rooms[0].runs[0]
            .cabinets
            .iter()
            .all(|c| c.width == l("36"))
    );
    click(&ctx, &mut app, "cabinet.glass");
    assert_eq!(
        app.session.project.cabinet(&id).unwrap().2.sections[0].fronts[0].infill,
        DoorInfill::Wood
    );
}
#[test]
fn sink_measurements_and_two_kitchen_faucets_are_available_before_add_and_counter_edits_keep_boxes()
{
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Sink");
    visible_click(&ctx, &mut app, "insert.sinks.0.width");
    edit(&ctx, &mut app, "insert.sinks.0.width", "45");
    visible_click(&ctx, &mut app, "insert.sink_size");
    visible_click(&ctx, &mut app, "insert.sinks.0.faucets.2");
    // Add/Cancel remain fixed outside the scrolling measured-sink form.
    click(&ctx, &mut app, "insert.add");
    let id = app.cabinet_id.clone().unwrap();
    let cab = app.session.project.cabinet(&id).unwrap().2;
    assert_eq!(cab.width, l("48"));
    assert_eq!(cab.sinks[0].width, l("45"));
    assert_eq!(cab.sinks[0].faucet_count, 2);
    assert_eq!(cab.sinks[0].faucet_style, FaucetStyle::Gooseneck);
    let height = cab.height;
    click(&ctx, &mut app, "space.menu");
    click(&ctx, &mut app, "design.countertop");
    edit(&ctx, &mut app, "countertop.thickness", "2");
    click(&ctx, &mut app, "countertop.close");
    assert_eq!(
        app.session.project.rooms[0].runs[0].external_top_thickness,
        l("2")
    );
    assert_eq!(app.session.project.cabinet(&id).unwrap().2.height, height);
}

#[test]
fn a_round_bathroom_sink_uses_its_diameter_and_one_compact_faucet_by_default() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    app.session.project.rooms[0].name = "Bathroom".into();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Sink");
    visible_click(&ctx, &mut app, "insert.sinks.0.shape.round");
    edit(&ctx, &mut app, "insert.sinks.0.width", "18");
    edit(&ctx, &mut app, "insert.width", "24");
    click(&ctx, &mut app, "insert.add");
    let cab = app
        .session
        .project
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    let sink = &cab.sinks[0];
    assert_eq!(sink.shape, SinkShape::Round);
    assert_eq!((sink.width, sink.depth), (l("18"), l("18")));
    assert_eq!(sink.faucet_count, 1);
    assert_eq!(sink.faucet_style, FaucetStyle::Compact);
    assert_eq!(
        crate::persistence::parse_project(&serde_json::to_string(&app.session.project).unwrap())
            .unwrap(),
        app.session.project
    );
}

#[test]
fn cooktop_shortcut_works_above_a_full_base_run_and_undo_preserves_cabinets() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let mut p = app.session.project.clone();
    p.rooms[0].runs[0].length = l("96");
    app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    let before = app.session.project.rooms[0].runs[0].cabinets.clone();
    visible_click(&ctx, &mut app, "appliance.add_cooktop");
    assert!(
        app.widget_rects.contains_key("appliance.bottom"),
        "keys {:?}",
        app.widget_rects.keys()
    );
    click(&ctx, &mut app, "appliance.add");
    let run = &app.session.project.rooms[0].runs[0];
    let o = &run.appliance_openings[0];
    assert_eq!(o.kind, ApplianceKind::Cooktop);
    assert_eq!(o.mount_height, l("35 1/2"));
    assert_eq!(o.height, l("1"));
    assert_eq!(run.cabinets, before);
    let id = o.id.clone();
    assert_eq!(app.selected, id);
    click(&ctx, &mut app, &format!("drawing.{id}"));
    assert!(app.widget_rects.contains_key("layout.opening.bottom"));
    click(&ctx, &mut app, "undo");
    assert!(
        app.session.project.rooms[0].runs[0]
            .appliance_openings
            .is_empty()
    );
    assert_eq!(app.session.project.rooms[0].runs[0].cabinets, before);
}
#[test]
fn appliance_first_picker_can_add_a_hood_over_a_range_and_edit_its_height() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let mut p = app.session.project.clone();
    p.rooms[0].runs[0].cabinets.clear();
    let range = crate::appliances::preset(ApplianceKind::Range, &p.rooms[0].runs[0], 0, l("0"));
    let range_id = range.id.clone();
    p.rooms[0].runs[0].appliance_openings.push(range);
    app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    click(&ctx, &mut app, &format!("drawing.{range_id}"));
    assert_eq!(app.selected, range_id, "keys {:?}", app.widget_rects.keys());
    visible_click(&ctx, &mut app, "appliance.add_hood");
    edit(&ctx, &mut app, "appliance.bottom", "68");
    click(&ctx, &mut app, "appliance.add");
    let hood = app.session.project.rooms[0].runs[0]
        .appliance_openings
        .iter()
        .find(|o| o.kind == ApplianceKind::RangeHood)
        .unwrap();
    assert_eq!(hood.mount_height, l("68"));
    let id = hood.id.clone();
    click(&ctx, &mut app, &format!("drawing.{id}"));
    edit(&ctx, &mut app, "layout.opening.bottom", "70");
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[1].mount_height,
        l("70")
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[1].mount_height,
        l("68")
    );
}
#[test]
fn appliance_picker_can_change_type_with_no_lower_gap_and_rejects_stale_commit() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.set_view_for_capture("elevation");
    click(&ctx, &mut app, "opening.menu");
    click(&ctx, &mut app, "opening.add.appliance");
    click(&ctx, &mut app, "appliance.kind");
    click(&ctx, &mut app, "appliance.kind.Microwave");
    edit(&ctx, &mut app, "appliance.offset", "102");
    click(&ctx, &mut app, "appliance.add");
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[0].kind,
        ApplianceKind::Microwave
    );
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[0].mount_height,
        l("54")
    );
    click(&ctx, &mut app, "opening.menu");
    click(&ctx, &mut app, "opening.add.appliance");
    edit(&ctx, &mut app, "appliance.offset", "102");
    app.session.project.revision += 1;
    let text = frame(&ctx, &mut app, vec![], Vec2::new(1600., 1000.));
    assert!(text.contains("design changed"));
    click(&ctx, &mut app, "appliance.add");
    assert_eq!(
        app.session.project.rooms[0].runs[0]
            .appliance_openings
            .len(),
        1
    );
}

fn isolated_appliance_app(project: Project) -> DesignerApp {
    let mut app = DesignerApp::new(
        project,
        Some(std::env::temp_dir().join(format!("appliance-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    app
}

#[test]
fn long_elevation_heading_does_not_overlap_fit_controls_at_minimum_window_size() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.project.rooms[0].runs[0].name =
        "Appliance wall with a long descriptive room name".into();
    app.set_view_for_capture("elevation");
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![], Vec2::new(1000., 700.));
    }
    let title = app.widget_rects["drawing.title"];
    let details = app.widget_rects["layout.fit_details"];
    assert!(
        !title.intersects(details) && title.width() > 500.,
        "{title:?} / {details:?}"
    );
}

#[test]
fn pass_through_add_select_edit_delete_and_undo_work_beside_the_existing_door_option() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    app.set_view_for_capture("elevation");
    click(&ctx, &mut app, "opening.menu");
    assert!(app.widget_rects.contains_key("opening.add.door"));
    click(&ctx, &mut app, "opening.add.pass_through");
    edit(&ctx, &mut app, "wall.offset", "36");
    edit(&ctx, &mut app, "wall.width", "42");
    click(&ctx, &mut app, "wall.add");
    let opening = app.session.project.rooms[0].obstacles[0].clone();
    assert_eq!(opening.kind, ObstacleKind::PassThrough);
    assert_eq!(opening.z, Length::ZERO);
    assert_eq!(opening.width, l("42"));
    click(&ctx, &mut app, &format!("drawing.{}", opening.id));
    assert!(!app.widget_rects.contains_key("wall.sill"));
    edit(&ctx, &mut app, "wall.width", "40");
    assert_eq!(app.session.project.rooms[0].obstacles[0].width, l("40"));
    let source = serde_json::to_string(&app.session.project).unwrap();
    let loaded = crate::persistence::parse_project(&source).unwrap();
    assert_eq!(loaded.rooms[0].obstacles[0].id, opening.id);
    click(&ctx, &mut app, "wall.delete");
    assert!(app.session.project.rooms[0].obstacles.is_empty());
    click(&ctx, &mut app, "undo");
    assert_eq!(app.session.project.rooms[0].obstacles[0].width, l("40"));
}

#[test]
fn clean_preview_hides_measurements_captions_and_editors_without_changing_the_design() {
    let ctx = egui::Context::default();
    let p = crate::persistence::load_project(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/planning-additions.cabinet.json"),
    )
    .unwrap();
    let mut app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    step(&ctx, &mut app, vec![]);
    let before = app.session.project.clone();
    let selection = app.selected.clone();
    let dirty = app.session.dirty;
    assert!(app.widget_rects.contains_key("dimension.run"));
    click(&ctx, &mut app, "drawing.preview");
    let text = frame(&ctx, &mut app, vec![], Vec2::new(1600., 1000.));
    assert!(text.contains("Back to design"));
    assert!(!app.widget_rects.keys().any(|k| k.starts_with("dimension.")));
    for key in [
        "details.viewport",
        "design.run_length",
        "design.ceiling",
        "design.add",
        "checks.toggle",
        "layout.fit_details",
    ] {
        assert!(!app.widget_rects.contains_key(key), "{key}");
    }
    for label in [
        "Kitchen window",
        "Dishwasher",
        "Empty space",
        "48 in",
        "9 ft",
    ] {
        assert!(
            !text.contains(label),
            "Unexpected preview label {label}: {text}"
        );
    }
    let cab = app.widget_rects["drawing.left"];
    let start = cab.center();
    let end = start + Vec2::new(80., 0.);
    step(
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
    step(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    step(
        &ctx,
        &mut app,
        vec![
            Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
            Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert_eq!(app.session.project, before);
    assert_eq!(app.selected, selection);
    assert_eq!(app.session.dirty, dirty);
    click(&ctx, &mut app, "drawing.preview");
    assert!(app.widget_rects.contains_key("dimension.run"));
    assert!(app.widget_rects.contains_key("design.run_length"));
    assert!(app.widget_rects.contains_key("details.viewport"));
    assert_eq!(app.selected, selection);
    assert_eq!(app.session.project, before);
}

#[test]
fn clicking_the_actual_empty_space_above_a_fridge_adds_its_linked_upper_and_selects_it() {
    let ctx = egui::Context::default();
    let mut p = defaults::empty_project();
    let mut run = Run::new("Fridge wall", RunKind::Wall);
    run.id = "fridge-wall".into();
    run.length = l("120");
    run.fitting_allowance = Length::ZERO;
    let mut fridge = crate::appliances::preset(ApplianceKind::Refrigerator, &run, 0, l("30"));
    fridge.id = "fridge".into();
    run.appliance_openings.push(fridge);
    p.rooms[0].runs = vec![run];
    let mut app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    step(&ctx, &mut app, vec![]);
    let before = app.session.project.clone();
    let fridge = app.widget_rects["drawing.fridge"];
    let above = Pos2::new(fridge.center().x, fridge.top() - fridge.height() / 4.);
    click_at(&ctx, &mut app, above);
    let upper = app.session.project.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| {
            c.above_appliance
                .as_ref()
                .is_some_and(|f| f.opening_id == "fridge")
        })
        .expect("The white space above the fridge must be clickable");
    assert_eq!(
        (upper.offset, upper.width, upper.mount_height, upper.height),
        (l("30"), l("36"), l("72"), l("36"))
    );
    assert_eq!(app.selected, upper.id);
    assert!(app.widget_rects.contains_key("cabinet.width"));
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings,
        before.rooms[0].runs[0].appliance_openings
    );
    click(&ctx, &mut app, "undo");
    assert!(app.session.project.rooms[0].runs[0].cabinets.is_empty());
}

#[test]
fn refrigerator_target_hides_in_preview_returns_after_undo_and_inspector_add_selects_the_upper() {
    let ctx = egui::Context::default();
    let mut p = defaults::empty_project();
    let mut run = Run::new("Fridge wall", RunKind::Wall);
    run.id = "fridge-wall".into();
    run.length = l("120");
    run.fitting_allowance = Length::ZERO;
    let mut fridge = crate::appliances::preset(ApplianceKind::Refrigerator, &run, 0, l("30"));
    fridge.id = "fridge".into();
    run.appliance_openings.push(fridge);
    p.rooms[0].runs = vec![run];
    let mut app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    step(&ctx, &mut app, vec![]);
    let before = app.session.project.clone();
    assert!(app.widget_rects.contains_key("drawing.fridge-upper:fridge"));
    click(&ctx, &mut app, "drawing.preview");
    assert!(!app.widget_rects.contains_key("drawing.fridge-upper:fridge"));
    assert_eq!(app.session.project, before);
    click(&ctx, &mut app, "drawing.preview");
    click(&ctx, &mut app, "drawing.fridge-upper:fridge");
    assert!(!app.widget_rects.contains_key("drawing.fridge-upper:fridge"));
    assert!(app.widget_rects.contains_key("cabinet.width"));
    click(&ctx, &mut app, "undo");
    assert!(app.widget_rects.contains_key("drawing.fridge-upper:fridge"));
    click(&ctx, &mut app, "drawing.fridge");
    visible_click(&ctx, &mut app, "layout.opening.add_fridge_upper");
    let cabinet = &app.session.project.rooms[0].runs[0].cabinets[0];
    assert_eq!(app.selected, cabinet.id);
    assert!(cabinet.above_appliance.is_some());
    assert!(app.widget_rects.contains_key("cabinet.width"));
}

#[test]
fn delete_and_backspace_remove_the_selected_cabinet_with_its_inspector_closed() {
    for key in [Key::Delete, Key::Backspace] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        app.set_view_for_capture("elevation");
        step(&ctx, &mut app, vec![]);
        let id = app.selected.clone();
        let neighbor = app.session.project.cabinet("b").unwrap().2.clone();
        click(&ctx, &mut app, "details.close");
        assert!(!app.widget_rects.contains_key("details.viewport"));
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        step(&ctx, &mut app, vec![]);
        assert!(
            app.session.project.cabinet(&id).is_none(),
            "{key:?} must work without the inspector"
        );
        assert_eq!(app.session.project.cabinet("b").unwrap().2, &neighbor);
        click(&ctx, &mut app, "undo");
        assert!(app.session.project.cabinet(&id).is_some());
    }
}
#[test]
fn dragging_a_dishwasher_over_a_wider_cabinet_swaps_their_places() {
    let ctx = egui::Context::default();
    let mut p = defaults::empty_project();
    let mut run = Run::new("Dishwasher wall", RunKind::Wall);
    run.id = "run".into();
    run.length = l("60");
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Drawers");
    c.id = "cabinet".into();
    c.width = l("36");
    c.offset = l("24");
    run.cabinets.push(c);
    let mut o = crate::appliances::preset(ApplianceKind::Dishwasher, &run, 0, l("0"));
    o.id = "dishwasher".into();
    run.appliance_openings.push(o);
    p.rooms[0].runs = vec![run];
    let mut app = isolated_appliance_app(p);
    app.set_view_for_capture("elevation");
    step(&ctx, &mut app, vec![]);
    let r = app.widget_rects["drawing.dishwasher"];
    let start = r.center();
    let end = start + Vec2::new(r.width() * 36. / 24., 0.);
    step(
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
    for fraction in [0.15, 0.35, 0.65, 1.] {
        step(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(start + (end - start) * fraction)],
        );
    }
    step(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    step(&ctx, &mut app, vec![]);
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[0].offset,
        l("36")
    );
    assert_eq!(
        app.session.project.cabinet("cabinet").unwrap().2.offset,
        l("0")
    );
    assert_eq!(app.selected, "dishwasher");
    click(&ctx, &mut app, "undo");
    assert_eq!(
        app.session.project.rooms[0].runs[0].appliance_openings[0].offset,
        l("0")
    );
}

#[test]
fn removal_keys_edit_text_and_do_not_remove_cabinets_in_preview_or_a_settings_dialog() {
    for key in [Key::Delete, Key::Backspace] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        app.set_view_for_capture("elevation");
        step(&ctx, &mut app, vec![]);
        let id = app.selected.clone();
        click(&ctx, &mut app, "cabinet.name");
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        step(&ctx, &mut app, vec![]);
        assert!(app.session.project.cabinet(&id).is_some());
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        click(&ctx, &mut app, "drawing.preview");
        let before = app.session.project.clone();
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        step(&ctx, &mut app, vec![]);
        assert_eq!(app.session.project, before);
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        click(&ctx, &mut app, "drawing.preview");
        click(&ctx, &mut app, "space.menu");
        click(&ctx, &mut app, "design.countertop");
        assert!(app.widget_rects.contains_key("countertop.close"));
        step(
            &ctx,
            &mut app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        step(&ctx, &mut app, vec![]);
        assert!(app.session.project.cabinet(&id).is_some());
    }
}

#[test]
fn multiple_sinks_are_added_before_insertion_then_centered_removed_and_customized_in_the_editor() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Sink");
    visible_click(&ctx, &mut app, "insert.sinks.0.width");
    edit(&ctx, &mut app, "insert.sinks.0.width", "18");
    visible_click(&ctx, &mut app, "insert.sinks.add");
    visible_click(&ctx, &mut app, "insert.width");
    edit(&ctx, &mut app, "insert.width", "60");
    assert!(
        app.session.project.rooms[0].runs[0].cabinets.is_empty(),
        "The insertion draft is only a preview"
    );
    visible_click(&ctx, &mut app, "insert.add");
    let id = app.cabinet_id.clone().unwrap();
    let positions = |app: &DesignerApp| {
        app.session
            .project
            .cabinet(&id)
            .unwrap()
            .2
            .sinks
            .iter()
            .map(|s| s.center_x)
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(&app), [l("15"), l("45")]);
    let ids: Vec<_> = app
        .session
        .project
        .cabinet(&id)
        .unwrap()
        .2
        .sinks
        .iter()
        .map(|s| s.id.clone())
        .collect();
    visible_click(&ctx, &mut app, "cabinet.sink.1.remove");
    assert_eq!(positions(&app), [l("30")]);
    click(&ctx, &mut app, "undo");
    assert_eq!(positions(&app), [l("15"), l("45")]);
    visible_click(&ctx, &mut app, "cabinet.sink.0.details");
    visible_click(&ctx, &mut app, "cabinet.sink.0.placement");
    visible_click(&ctx, &mut app, "cabinet.sink.0.center_x");
    edit(&ctx, &mut app, "cabinet.sink.0.center_x", "14");
    visible_click(&ctx, &mut app, "cabinet.width");
    edit(&ctx, &mut app, "cabinet.width", "54");
    assert_eq!(positions(&app), [l("14"), l("45")]);
    visible_click(&ctx, &mut app, "cabinet.sink.even");
    assert_eq!(positions(&app), [l("13 1/2"), l("40 1/2")]);
    let c = app.session.project.cabinet(&id).unwrap().2;
    assert_eq!(
        c.sinks.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(c.sections.len(), 1);
    let reopened =
        crate::persistence::parse_project(&serde_json::to_string(&app.session.project).unwrap())
            .unwrap();
    assert_eq!(reopened, app.session.project);
}

#[test]
fn custom_sink_center_in_the_add_form_survives_subsequent_frames_and_width_edit() {
    let ctx = egui::Context::default();
    let mut app = measured_empty_app();
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Sink");
    visible_click(&ctx, &mut app, "insert.sinks.0.placement");
    visible_click(&ctx, &mut app, "insert.sinks.0.center_x");
    edit(&ctx, &mut app, "insert.sinks.0.center_x", "17");
    for _ in 0..6 {
        step(&ctx, &mut app, vec![]);
    }
    visible_click(&ctx, &mut app, "insert.width");
    edit(&ctx, &mut app, "insert.width", "42");
    visible_click(&ctx, &mut app, "insert.add");
    let c = app
        .session
        .project
        .cabinet(app.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(c.sinks[0].center_x, l("17"));
    assert_eq!(c.width, l("42"));
}
