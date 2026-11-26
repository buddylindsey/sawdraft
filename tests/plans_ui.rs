#![cfg(feature = "gui")]
use cabinet_designer::{
    persistence,
    ui::{DesignerApp, Destination, WorkshopTab, Workspace},
};
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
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
