#![cfg(feature = "gui")]
use crate::{
    persistence,
    ui::{DesignerApp, Destination, WorkshopTab, Workspace},
};
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
// These rendered-content tests wait for the real worker; lifecycle tests keep it blocked.
fn frame(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
    let mut text = raw_frame(ctx, app, size, events);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while app.report_work_pending() {
        assert!(
            std::time::Instant::now() < deadline,
            "cutting report did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
        text = raw_frame(ctx, app, size, vec![]);
    }
    // Poll the terminal result even if the worker completed between observations.
    if text.contains("Preparing this report") {
        text = raw_frame(ctx, app, size, vec![]);
    }
    text
}
fn raw_frame(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, events: Vec<Event>) -> String {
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
    for _ in 0..24 {
        let r = *app.widget_rects.get(key).unwrap_or_else(|| {
            panic!(
                "Missing {key}; available {:?}",
                app.widget_rects.keys().collect::<Vec<_>>()
            )
        });
        let Some(view) = if key.starts_with("cutting.material.") {
            app.widget_rects.get("cutting.material.viewport")
        } else {
            app.widget_rects.get("cutting.viewport")
        }
        .copied() else {
            break;
        };
        if !key.starts_with("blank.")
            && !key.starts_with("cutting.placement.")
            && !key.starts_with("cutting.material.")
        {
            break;
        }
        if view.shrink(2.).contains_rect(r) {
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
                            -180.
                        } else {
                            180.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..6 {
            frame(ctx, app, size, vec![]);
        }
    }
    let r = *app.widget_rects.get(key).unwrap_or_else(|| {
        panic!(
            "Missing {key}; available {:?}",
            app.widget_rects.keys().collect::<Vec<_>>()
        )
    });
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

fn app(project: crate::model::Project) -> DesignerApp {
    let mut app = DesignerApp::new(
        project,
        Some(std::env::temp_dir().join(format!("cut-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    app.destination = Destination::Plans;
    app.workshop_tab = WorkshopTab::Cutting;
    app.workspace = Workspace::Cutting;
    app
}
#[test]
fn material_filter_and_review_keep_scope_totals_and_project_truth_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let p = persistence::parse_project(include_str!(
            "../../examples/planning-additions.cabinet.json"
        ))
        .unwrap();
        let mut app = app(p);
        let ctx = egui::Context::default();
        let before = app.session.project.clone();
        let design = serde_json::to_value(&app.session.design).unwrap();
        let cuts = crate::cutting::optimize(&before, &app.session.design);
        let original_cuts = serde_json::to_value(&cuts).unwrap();
        let costs = crate::estimate::estimate(&before, &app.session.design, &cuts);
        let summary = crate::workshop::summarize(&before, &app.session.design, &cuts, &costs);
        let counts = (summary.allocated_blanks, summary.schedule_only_blanks);
        let measured_width = summary.blank_groups[0].batches[0].width;
        for _ in 0..4 {
            frame(&ctx, &mut app, size, vec![]);
        }
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("Cut your parts") && text.contains("Batch cut list"),
            "{text}"
        );
        assert!(
            text.contains(&counts.0.to_string()) && text.contains(&counts.1.to_string()),
            "{text}"
        );
        assert!(
            text.contains("Buying quantities are in Shopping")
                && text.contains("pieces aren't included yet")
        );
        assert!(
            text.contains(&crate::build_packet::format_fabrication_measurement(
                measured_width,
                crate::measure::DisplayUnits::Inches,
                crate::build_packet::MeasurementKind::Ordinary,
            ))
        );
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "settings.project");
        click(&ctx, &mut app, size, "units.Millimeters");
        click(&ctx, &mut app, size, "setup.close");
        let metric_text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            metric_text.contains(&crate::build_packet::format_fabrication_measurement(
                measured_width,
                crate::measure::DisplayUnits::Millimeters,
                crate::build_packet::MeasurementKind::Ordinary,
            )) && metric_text.contains("mm"),
            "cut sizes follow selected millimeters: {metric_text}"
        );
        for key in [
            "plans.print",
            "cutting.summary.mapped",
            "cutting.summary.bulk",
            "cutting.summary.stock",
            "cutting.material",
            "cutting.review",
        ] {
            assert!(
                Rect::from_min_size(Pos2::ZERO, size).contains_rect(
                    *app.widget_rects.get(key).unwrap_or_else(|| panic!(
                        "Missing {key}; available {:?}",
                        app.widget_rects.keys().collect::<Vec<_>>()
                    ))
                ),
                "{key}"
            );
        }
        click(&ctx, &mut app, size, "cutting.material");
        click(&ctx, &mut app, size, "cutting.material.poplar");
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("Totals cover the selected") && text.contains("hardwood pieces"),
            "size={size:?}: {text}"
        );
        click(&ctx, &mut app, size, "cutting.tab.maps");
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(text.contains("No sheet layouts"), "{text}");
        click(&ctx, &mut app, size, "cutting.review");
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("These pieces are excluded") && text.contains("All materials"),
            "Review clears a stale material filter: {text}"
        );
        click(&ctx, &mut app, size, "cutting.tab.blanks");
        click(&ctx, &mut app, size, "scope.selector");
        click(&ctx, &mut app, size, "target.run.sink-wall");
        assert!(frame(&ctx, &mut app, size, vec![]).contains("Sink wall"));
        assert_eq!(app.session.project, before);
        assert_eq!(serde_json::to_value(&app.session.design).unwrap(), design);
        assert_eq!(
            serde_json::to_value(crate::cutting::optimize(
                &app.session.project,
                &app.session.design
            ))
            .unwrap(),
            original_cuts
        );
    }
}
fn limited_stock() -> DesignerApp {
    use crate::{defaults, measure::Length as L, model::*};
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Shop test", RunKind::Wall);
    run.id = "run".into();
    let mut c = Cabinet::preset(CabinetKind::Base, "Cabinet");
    c.id = "cab".into();
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply34")
        .unwrap()
        .clone();
    stock.width = L::whole(24);
    stock.length = L::whole(24);
    stock.available = Some(2);
    stock.package_quantity = 1;
    stock.price_unit = PriceUnit::Each;
    p.stocks = vec![stock];
    let room = p.rooms[0].id.clone();
    let mut app = app(p);
    app.session.design = Design {
        parts: vec![Part {
            id: "panel".into(),
            cabinet_id: "cab".into(),
            run_id: "run".into(),
            room_id: room,
            name: "Cabinet side".into(),
            role: "case-side".into(),
            material_id: "ply34".into(),
            width: L::whole(20),
            length: L::whole(20),
            thickness: L::inch(3, 4),
            finished_width: L::inch(79, 4),
            finished_length: L::whole(20),
            finished_thickness: None,
            quantity: 3,
            grain: Grain::AlongLength,
            allow_rotation: false,
            origin: [L::ZERO; 3],
            axes: [Axis::X, Axis::Z],
            machining: vec![],
            ready: true,
            notes: vec![],
            assembly_step: 1,
            shared_with: vec![],
        }],
        ..Default::default()
    };
    app
}
#[test]
fn limited_stock_shows_only_ready_keys_and_map_part_inspection_returns_without_changes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let mut app = limited_stock();
        let ctx = egui::Context::default();
        let before = app.session.project.clone();
        let design = serde_json::to_value(&app.session.design).unwrap();
        let cuts = crate::cutting::optimize(&before, &app.session.design);
        // Each 24-inch square fits one 20-inch square; only two sheets exist for three blanks.
        assert_eq!(cuts.sheets.len(), 2);
        assert_eq!(cuts.exclusions.iter().map(|x| x.quantity).sum::<u32>(), 1);
        assert!(
            cuts.sheets
                .iter()
                .flat_map(|s| &s.placements)
                .all(|p| !p.rotated)
        );
        let target = cuts.sheets[1].id.clone();
        for _ in 0..4 {
            frame(&ctx, &mut app, size, vec![]);
        }
        click(&ctx, &mut app, size, "blank.labels.panel");
        // Move the read-only key label into the actual viewport after expanding a small-window row.
        click(&ctx, &mut app, size, "blank.mapped_keys.panel");
        let text = frame(&ctx, &mut app, size, vec![]);
        assert!(
            text.contains("B01-P01") && text.contains("B01-P02") && !text.contains("B01-P03"),
            "size={size:?} Excluded instance is not a mapped key: {text}"
        );
        assert!(text.contains("Finish to 19 3/4 in"), "{text}");
        click(&ctx, &mut app, size, &format!("blank.map.panel.{target}"));
        for _ in 0..25 {
            frame(&ctx, &mut app, size, vec![]);
        }
        assert_eq!(
            app.widget_rects
                .keys()
                .filter(|k| k.starts_with("cutting.map_header."))
                .count(),
            1,
            "Only the selected sheet should be laid out"
        );
        let viewport = app.widget_rects["cutting.viewport"];
        let header = app.widget_rects[&format!("cutting.map_header.{target}")];
        assert!(viewport.expand(2.).intersects(header));
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "settings.project");
        click(&ctx, &mut app, size, "units.Millimeters");
        click(&ctx, &mut app, size, "setup.close");
        let metric_map = frame(&ctx, &mut app, size, vec![]);
        assert!(
            metric_map.contains("609.6 mm"),
            "map dimensions follow selected millimeters: {metric_map}"
        );
        click(
            &ctx,
            &mut app,
            size,
            &format!("cutting.placement.{target}.panel.2"),
        );
        assert_eq!(app.selected, "panel");
        assert!(app.widget_rects.contains_key("detail.back"));
        click(&ctx, &mut app, size, "detail.back");
        assert_eq!(app.destination, Destination::Plans);
        assert_eq!(app.workshop_tab, WorkshopTab::Cutting);
        assert_eq!(app.session.project, before);
        assert_eq!(serde_json::to_value(&app.session.design).unwrap(), design);
    }
}
#[test]
fn empty_cut_list_keeps_its_controls_and_has_explicit_empty_views() {
    let size = Vec2::new(1000., 700.);
    let mut app = app(crate::defaults::legacy_project());
    let before = app.session.project.clone();
    let ctx = egui::Context::default();
    for _ in 0..4 {
        frame(&ctx, &mut app, size, vec![]);
    }
    assert!(frame(&ctx, &mut app, size, vec![]).contains("No ready pieces"));
    assert!(!app.widget_rects.contains_key("cutting.review"));
    click(&ctx, &mut app, size, "cutting.tab.maps");
    assert!(frame(&ctx, &mut app, size, vec![]).contains("No sheet layouts"));
    click(&ctx, &mut app, size, "cutting.tab.unreleased");
    assert!(frame(&ctx, &mut app, size, vec![]).contains("No excluded pieces in this view"));
    assert_eq!(app.session.project, before);
}

#[test]
fn existing_hardwood_map_and_bulk_remainder_keep_their_distinct_physical_keys() {
    use crate::model::StockKind;
    let mut app = limited_stock();
    let stock = &mut app.session.project.stocks[0];
    stock.kind = StockKind::Board;
    stock.material_id = "poplar".into();
    stock.existing = true;
    stock.available = Some(1);
    app.session.design.parts[0].material_id = "poplar".into();
    let cuts = crate::cutting::optimize(&app.session.project, &app.session.design);
    assert_eq!(cuts.boards.len(), 1);
    assert!(cuts.boards[0].existing);
    assert_eq!(
        cuts.schedule_only.iter().map(|s| s.quantity).sum::<u32>(),
        2
    );
    assert!(cuts.exclusions.is_empty());
    let before = app.session.project.clone();
    let size = Vec2::new(1600., 1000.);
    let ctx = egui::Context::default();
    for _ in 0..4 {
        frame(&ctx, &mut app, size, vec![]);
    }
    click(&ctx, &mut app, size, "blank.labels.panel");
    let text = frame(&ctx, &mut app, size, vec![]);
    assert!(
        text.contains("On layouts: B01-P01")
            && text.contains("Label pieces: B01-P01, B01-P02, B01-P03"),
        "{text}"
    );
    assert!(!app.widget_rects.contains_key("cutting.review"));
    assert_eq!(app.session.project, before);
}
