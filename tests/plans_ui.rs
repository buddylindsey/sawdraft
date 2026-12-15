#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    persistence,
    ui::{DesignerApp, Destination, WorkshopTab, Workspace},
};
fn frame(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(s: &egui::Shape, out: &mut String) {
        match s {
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
    let mut text = String::new();
    for s in out.shapes {
        collect(&s.shape, &mut text);
    }
    text
}
fn click(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, key: &str) {
    for _ in 0..3 {
        frame(ctx, app, size, vec![]);
    }
    if key.starts_with("plans.part-select.") || matches!(key, "plans.inspect-part" | "plans.method")
    {
        for _ in 0..35 {
            let r = app.widget_rects[key];
            let view = app.widget_rects["workshop.viewport"];
            if view.shrink(4.).contains(r.center()) {
                break;
            }
            frame(
                ctx,
                app,
                size,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if r.center().y > view.center().y {
                                -150.
                            } else {
                                150.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..3 {
                frame(ctx, app, size, vec![]);
            }
        }
        assert!(app.widget_rects["workshop.viewport"].contains(app.widget_rects[key].center()));
    }
    let r = app.widget_rects[key];
    assert!(
        Rect::from_min_size(Pos2::ZERO, size).contains_rect(r),
        "{key}: {r:?}"
    );
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            size,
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
    for _ in 0..3 {
        frame(ctx, app, size, vec![]);
    }
}
#[test]
fn guides_navigate_all_sections_at_both_sizes_and_preserve_source_and_return_context() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let p =
            persistence::parse_project(include_str!("../examples/planning-additions.cabinet.json"))
                .unwrap();
        let before = p.clone();
        let mut app = DesignerApp::new(
            p,
            Some(std::env::temp_dir().join(format!("plans-ui-{}.json", uuid::Uuid::new_v4()))),
        );
        let ctx = egui::Context::default();
        app.destination = Destination::Plans;
        app.workspace = Workspace::Cutting;
        app.workshop_tab = WorkshopTab::Assembly;
        for _ in 0..3 {
            frame(&ctx, &mut app, size, vec![]);
        }
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("Build your cabinets")
                && text.contains("Cabinet guides")
                && text.contains("Cabinet box"),
            "{text}"
        );
        assert!(
            text.contains("31 in") && text.contains("23 1/4 in"),
            "Actual case, not frame depth: {text}"
        );
        assert!(
            app.widget_rects
                .contains_key("plans.joint.left/case-side-left.groove")
                || app
                    .widget_rects
                    .keys()
                    .any(|k| k.starts_with("plans.joint."))
        );
        assert!(!app.widget_rects.contains_key("details.viewport"));
        assert!(app.widget_rects["plans.print"].right() <= size.x);
        for (index, label) in [
            "Kick plate",
            "Cabinet box",
            "Face frame",
            "Drawer boxes",
            "Doors & fronts",
            "Hardware",
        ]
        .iter()
        .enumerate()
        {
            click(&ctx, &mut app, size, &format!("plans.section.{index}"));
            let text = frame(&ctx, &mut app, size, vec![]);
            assert!(text.contains(label), "{label}: {text}");
            if index < 5 {
                let names = [
                    "Kick plate",
                    "Carcass",
                    "Face frame",
                    "Drawers",
                    "Doors and fronts",
                ];
                assert!(
                    app.widget_rects
                        .contains_key(&format!("plans.assembly.{}.Front", names[index]))
                );
            }
            if index == 3 {
                assert!(
                    app.widget_rects
                        .keys()
                        .any(|k| k.starts_with("plans.joint.")),
                    "Drawer groove closeup remains directly in the guide"
                );
            }
            if index == 5 {
                assert!(
                    text.contains("Hardware & installation dimensions"),
                    "Hardware click must change the guide: {text}"
                );
            }
            assert_eq!(*app.session.project(), before);
        }
        click(&ctx, &mut app, size, "scope.selector");
        click(&ctx, &mut app, size, "target.run.sink-wall");
        assert!(frame(&ctx, &mut app, size, vec![]).contains("Sink wall"));
        click(&ctx, &mut app, size, "plans.cabinet.chooser");
        click(&ctx, &mut app, size, "plans.cabinet.upper-left");
        click(&ctx, &mut app, size, "plans.section.1");
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(text.contains("mounting height"));
        assert!(!text.contains("+ independent kick plate"));
        click(&ctx, &mut app, size, "workshop.assembly.cabinet.upper-left");
        assert!(app.widget_rects.contains_key("detail.back"));
        click(&ctx, &mut app, size, "detail.back");
        assert_eq!(app.destination, Destination::Plans);
        click(&ctx, &mut app, size, "workshop.tab.cutting");
        assert_eq!(app.workshop_tab, WorkshopTab::Cutting);
        click(&ctx, &mut app, size, "workshop.tab.assembly");
        click(&ctx, &mut app, size, "plans.edit");
        assert_eq!(app.destination, Destination::Design);
        assert_eq!(app.cabinet_id.as_deref(), Some("upper-left"));
        assert_eq!(*app.session.project(), before);
    }
}

#[path = "support/performance_house.rs"]
mod performance_house;

#[test]
#[ignore = "developer timing audit; no wall-clock assertion"]
fn measure_house_plan_scrolling() {
    use std::time::Instant;
    let p = if let Ok(path) = std::env::var("SAWDRAFT_PERF_PROJECT") {
        persistence::parse_project(&std::fs::read_to_string(path).unwrap()).unwrap()
    } else {
        performance_house::house()
    };
    let before = p.clone();
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("plans-perf-{}.json", uuid::Uuid::new_v4()))),
    );
    let ctx = egui::Context::default();
    let size = Vec2::new(1000., 700.);
    app.destination = Destination::Plans;
    app.workshop_tab = WorkshopTab::Assembly;
    let start = Instant::now();
    frame(&ctx, &mut app, size, vec![]);
    println!(
        "PERF Plans cold: {:.2} ms; {} parts",
        start.elapsed().as_secs_f64() * 1000.,
        app.session.design().parts.len()
    );
    let mut times = vec![];
    for i in 0..30 {
        let pos = app.widget_rects["workshop.viewport"].center();
        let start = Instant::now();
        frame(
            &ctx,
            &mut app,
            size,
            vec![
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., if i < 15 { -65. } else { 65. }),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "PERF Plans scroll: median {:.2} ms; p95 {:.2} ms; max {:.2} ms",
        times[15], times[28], times[29]
    );
    assert_eq!(*app.session.project(), before);
}

#[test]
fn selected_cut_row_shows_its_actual_joint_and_part_inspection_without_changing_design() {
    use sawdraft::{defaults, measure::Length, model::*};
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut p = defaults::empty_project();
        p.materials
            .iter_mut()
            .find(|m| m.id == "diy-ply34")
            .unwrap()
            .thickness = "3/4".parse().unwrap();
        p.profiles[0].back_setback = "3/4".parse().unwrap();
        let mut run = Run::new("Kitchen wall", RunKind::Wall);
        let mut c = Cabinet::preset(CabinetKind::Upper, "Test upper");
        c.id = "test-upper".into();
        c.width = Length::whole(36);
        run.cabinets.push(c);
        p.rooms[0].runs.push(run);
        let before = p.clone();
        let mut app = DesignerApp::new(
            p,
            Some(
                std::env::temp_dir().join(format!("plans-selection-{}.json", uuid::Uuid::new_v4())),
            ),
        );
        app.destination = Destination::Plans;
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut app, size, vec![]);
        }
        click(
            &ctx,
            &mut app,
            size,
            "plans.part-select.test-upper/case-bottom",
        );
        for _ in 0..25 {
            let r = app.widget_rects["plans.operations"];
            let view = app.widget_rects["workshop.viewport"];
            if view.shrink(4.).contains(r.center()) {
                break;
            }
            frame(
                &ctx,
                &mut app,
                size,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., -100.),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("From drawn left 0 in · from drawn bottom 3/4 in"),
            "{text}"
        );
        assert!(
            text.contains("34 1/2 in wide × 1/4 in long × 1/4 in deep"),
            "{text}"
        );
        assert!(text.contains("underside"), "{text}");
        click(&ctx, &mut app, size, "plans.inspect-part");
        assert_eq!(app.selected, "test-upper/case-bottom");
        assert!(app.widget_rects.contains_key("detail.back"));
        click(&ctx, &mut app, size, "detail.back");
        assert_eq!(app.destination, Destination::Plans);
        click(&ctx, &mut app, size, "plans.method");
        assert_eq!(*app.session.project(), before);
        let reopened =
            persistence::parse_project(&serde_json::to_string(app.session.project()).unwrap())
                .unwrap();
        assert_eq!(reopened, before);
    }
}
