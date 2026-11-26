#![cfg(feature = "gui")]
#[path = "support/layout_variations.rs"]
mod variations;
use cabinet_designer::{layout, measure::Length, model::Severity, persistence, ui::DesignerApp};
use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};

fn render(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn texts(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                out.push_str(&t.galley.job.text);
                out.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    texts(s, out)
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for s in output.shapes {
        texts(&s.shape, &mut text);
    }
    text
}

#[test]
fn varied_layout_measurements_scale_exactly_and_labels_remain_separate_at_both_sizes() {
    for name in variations::NAMES {
        let p = variations::fixture(name);
        assert!(
            !layout::conflicts(&p, "wall")
                .iter()
                .any(|i| i.severity == Severity::Error),
            "{name}: {:?}",
            layout::conflicts(&p, "wall")
        );
        assert_eq!(
            persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap(),
            p
        );
        for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
            let ctx = egui::Context::default();
            let mut app = DesignerApp::new(
                p.clone(),
                Some(
                    std::env::temp_dir()
                        .join(format!("layout-audit-{}.json", uuid::Uuid::new_v4())),
                ),
            );
            app.session.path = None;
            app.set_view_for_capture("elevation");
            app.cabinet_id = None;
            app.selected = "wall".into();
            let face = if *name == "island-back" { 1 } else { 0 };
            if face == 1 {
                for _ in 0..3 {
                    render(&ctx, &mut app, size);
                }
                for key in ["layout.fit_details", "layout.row.1", "layout.fit_details"] {
                    let pos = app.widget_rects[key].center();
                    for pressed in [true, false] {
                        let _ = ctx.run(
                            RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                events: vec![
                                    egui::Event::PointerMoved(pos),
                                    egui::Event::PointerButton {
                                        pos,
                                        button: egui::PointerButton::Primary,
                                        pressed,
                                        modifiers: egui::Modifiers::NONE,
                                    },
                                ],
                                ..Default::default()
                            },
                            |ctx| app.show(ctx),
                        );
                    }
                    for _ in 0..3 {
                        render(&ctx, &mut app, size);
                    }
                }
            }
            let mut text = String::new();
            for _ in 0..5 {
                text = render(&ctx, &mut app, size);
            }
            assert!(
                !text.contains("First use of widget ID"),
                "{name}: duplicate UI IDs"
            );
            assert_eq!(
                *app.session.project(),
                p,
                "render must be read-only: {name}"
            );
            let canvas = app.widget_rects["drawing.canvas"];
            let dimensions: Vec<_> = app
                .widget_rects
                .iter()
                .filter(|(k, _)| k.starts_with("dimension."))
                .collect();
            for (i, (key, bounds)) in dimensions.iter().enumerate() {
                assert!(
                    canvas.contains_rect(**bounds),
                    "{name}/{size:?}: {key} outside canvas: {bounds:?}"
                );
                for (other, rect) in dimensions.iter().skip(i + 1) {
                    assert!(
                        !bounds.expand(1.).intersects(**rect),
                        "{name}/{size:?}: {key} collides with {other}"
                    );
                }
            }
            let r = &p.rooms[0].runs[0];
            let items: Vec<_> = r
                .cabinets
                .iter()
                .filter(|c| c.row == face)
                .map(|c| (&c.id, c.offset, c.width, c.height))
                .chain(
                    r.appliance_openings
                        .iter()
                        .filter(|o| o.row == face)
                        .map(|o| (&o.id, o.offset, o.width, o.height)),
                )
                .collect();
            let spans: std::collections::BTreeSet<_> =
                items.iter().map(|(_, x, w, _)| (*x, *w)).collect();
            let width_labels = app
                .widget_rects
                .keys()
                .filter(|key| key.starts_with("dimension.width."))
                .count();
            assert_eq!(
                width_labels,
                spans.len(),
                "{name}: each distinct horizontal span needs one width label"
            );
            let first = items[0];
            let first_rect = app.widget_rects[&format!("drawing.{}", first.0)];
            let scale = first_rect.width() / first.2.inches() as f32;
            let origin = first_rect.left() - first.1.inches() as f32 * scale;
            let run_label = app.widget_rects["dimension.run"];
            assert!(
                (run_label.center().x - (origin + r.length.inches() as f32 * scale / 2.)).abs()
                    < 0.2,
                "{name}: total width guide must be centered"
            );
            assert!(
                text.contains(&r.length.display()),
                "{name}: missing total run measurement"
            );
            assert!(text.contains(
                if r.effective_ceiling(p.rooms[0].ceiling) == variations::n("96") {
                    "Ceiling 8 ft"
                } else {
                    "Ceiling 9 ft"
                }
            ));
            for (id, x, w, h) in items {
                let rect = app.widget_rects[&format!("drawing.{id}")];
                assert!(
                    (rect.left() - (origin + x.inches() as f32 * scale)).abs() < 0.2,
                    "{name}: {id} position"
                );
                assert!(
                    (rect.width() - w.inches() as f32 * scale).abs() < 0.2,
                    "{name}: {id} width"
                );
                assert!(
                    (rect.height() - h.inches() as f32 * scale).abs() < 0.2,
                    "{name}: {id} height"
                );
                assert!(canvas.contains_rect(rect), "{name}: {id} not fully visible");
                if let Some(label) = app.widget_rects.get(&format!("dimension.width.{id}")) {
                    assert!(
                        (label.center().x - rect.center().x).abs() < 0.2,
                        "{name}: width label not over its object"
                    );
                }
            }
            // Independent fixture sums, not a duplicate of the drawing's dimension arithmetic.
            if *name == "fractional" {
                assert_eq!(r.length, variations::n("120 1/2"));
                assert_eq!(r.cabinets[3].offset, variations::n("93 1/2"));
            }
            if *name == "fridge-8ft" {
                let upper = r
                    .cabinets
                    .iter()
                    .find(|c| c.above_appliance.is_some())
                    .unwrap();
                assert_eq!(
                    (upper.mount_height, upper.height),
                    (variations::n("72"), variations::n("22"))
                );
            }
            for c in r.cabinets.iter().filter(|c| !c.sinks.is_empty()) {
                let expected: Vec<Length> = match *name {
                    "double-vanity" => vec![variations::n("15"), variations::n("45")],
                    "triple-sinks" => vec![
                        variations::n("16"),
                        variations::n("48"),
                        variations::n("80"),
                    ],
                    _ => vec![variations::n("24")],
                };
                assert_eq!(
                    c.sinks.iter().map(|s| s.center_x).collect::<Vec<_>>(),
                    expected
                );
            }
        }
    }
}
