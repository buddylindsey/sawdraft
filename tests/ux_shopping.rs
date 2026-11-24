#![cfg(feature = "gui")]
use cabinet_designer::{
    defaults,
    measure::Length,
    model::*,
    ui::{DesignerApp, Destination, Workspace},
};
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600., 1000.))),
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
    let mut text = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}
fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    for _ in 0..3 {
        frame(ctx, app, vec![]);
    }
    if key.starts_with("purchase.") && !app.widget_rects.contains_key(key) {
        for _ in 0..12 {
            let Some(viewport) = app.widget_rects.get("shopping.viewport").copied() else {
                break;
            };
            frame(
                ctx,
                app,
                vec![
                    Event::PointerMoved(viewport.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., -520.),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..4 {
                frame(ctx, app, vec![]);
            }
            if app.widget_rects.contains_key(key) {
                break;
            }
        }
    }
    let pos = app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing control {key}"))
        .center();
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    frame(ctx, app, vec![]);
}
fn open_advanced_purchasing(ctx: &egui::Context, app: &mut DesignerApp) {
    click(ctx, app, "shopping.advanced");
}
fn click_visible(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    let pos = app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing visible control {key}"))
        .center();
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    frame(ctx, app, vec![]);
}
fn fixture() -> DesignerApp {
    let mut p = defaults::empty_project();
    p.id = "shopping-home".into();
    p.name = "Our house".into();
    let mut run = Run::new("Kitchen", RunKind::Wall);
    run.id = "kitchen".into();
    let mut cab = Cabinet::preset(CabinetKind::Base, "Sink base");
    cab.id = "base".into();
    run.cabinets.push(cab);
    p.rooms[0].runs = vec![run];
    p.stocks
        .retain(|s| s.kind == StockKind::Sheet && s.material_id == "ply34");
    for stock in &mut p.stocks {
        stock.package_quantity = 2;
        stock.price_unit = PriceUnit::Package;
        stock.price_cents = Some(10000);
    }
    let hardware = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap();
    hardware.price_unit = PriceUnit::Pair;
    hardware.package_quantity = 3;
    hardware.price_cents = Some(1200);
    let hardware_id = hardware.id.clone();
    let room_id = p.rooms[0].id.clone();
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("shopping-ux-{}.json", new_id("test")))),
    );
    app.session.path = None;
    app.workspace = Workspace::Purchases;
    app.destination = Destination::Shopping;
    app.session.design = Design {
        parts: vec![Part {
            id: "panel".into(),
            cabinet_id: "base".into(),
            room_id,
            run_id: "kitchen".into(),
            name: "Cabinet side".into(),
            role: "side".into(),
            material_id: "ply34".into(),
            width: Length::whole(12),
            length: Length::whole(20),
            thickness: "3/4".parse().unwrap(),
            finished_width: Length::whole(12),
            finished_length: Length::whole(20),
            quantity: 1,
            grain: Grain::AlongLength,
            allow_rotation: false,
            origin: [Length::ZERO; 3],
            axes: [Axis::X, Axis::Z],
            machining: vec![],
            ready: true,
            notes: vec![],
            assembly_step: 1,
            shared_with: vec![],
        }],
        hardware: vec![HardwareUse {
            hardware_id,
            cabinet_id: "base".into(),
            quantity: 4,
            purpose: "Doors".into(),
            ready: true,
        }],
        ..Default::default()
    };
    app
}
#[test]
fn buying_rows_show_physical_stock_and_hardware_package_contents_then_reveal_details() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("2 sheets"), "{text}");
    assert!(
        text.contains("6 pairs")
            && text.contains("3 pairs per package")
            && text.contains("2 packages"),
        "{text}"
    );
    assert!(
        !text.contains("Purchase scope and cost allocation"),
        "Advanced purchasing details stay closed by default: {text}"
    );
    assert!(text.contains("Our house"));
    assert!(text.contains("Plywood & sheet goods"));
    assert!(!text.contains("whole stock pieces/packages"));
    assert!(!text.contains("Captured scope shopping-home"));
    assert!(!text.contains("Required installed:"));
    open_advanced_purchasing(&ctx, &mut app);
    let text = frame(&ctx, &mut app, vec![]);
    assert!(
        text.contains("Purchase scope and cost allocation"),
        "{text}"
    );
    assert!(!text.contains("Share of house purchases"));
    assert!(text.contains("Sheet goods"));
    let hardware_id = app.session.design.hardware[0].hardware_id.clone();
    let key = format!("purchase.details.{hardware_id}");
    click_visible(&ctx, &mut app, &key);
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("Required installed: 4 pairs"), "{text}");
    assert!(text.contains("package surplus: 2 pairs"));
    assert!(
        app.widget_rects
            .keys()
            .any(|k| k.starts_with("purchase.cabinet."))
    );
}
#[test]
fn all_excluded_parts_produce_unavailable_estimate_instead_of_zero_build_cost() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.design.hardware.clear();
    app.session.design.parts[0].width = Length::whole(200);
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    open_advanced_purchasing(&ctx, &mut app);
    let text = frame(&ctx, &mut app, vec![]);
    assert!(
        text.contains("Estimate unavailable for Our house"),
        "{text}"
    );
    assert!(text.contains("1 excluded parts"));
    assert!(!text.contains("0.00 estimated purchase cost"));
}

#[test]
fn allocations_hide_buy_rows_and_missing_prices_stay_explicit() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    open_advanced_purchasing(&ctx, &mut app);
    click(&ctx, &mut app, "shopping.basis.options");
    click(&ctx, &mut app, "shopping.basis.allocation");
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("Share of house purchase cost"), "{text}");
    assert!(
        !text.contains("2 sheets"),
        "Allocation is not presented as a separate buy list: {text}"
    );
    assert!(!text.contains("consumed raw panels"));
    assert!(text.contains("not a separate shopping list"));
    let mut app = fixture();
    for stock in &mut app.session.project.stocks {
        stock.price_cents = None;
    }
    app.session.design.hardware.clear();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    open_advanced_purchasing(&ctx, &mut app);
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("1 missing prices"), "{text}");
    assert!(text.contains("Estimate unavailable"));
    assert!(text.contains("Price missing"));
}

#[test]
fn board_foot_pricing_still_displays_a_whole_board_to_buy() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session
        .project
        .hardwood_purchasing
        .get_mut("poplar")
        .unwrap_or_else(|| {
            panic!(
                "No advanced cutting map link was rendered; keys: {:?}",
                app.widget_rects.keys().collect::<Vec<_>>()
            )
        })
        .mode = HardwoodMode::MeasuredBoards;
    let mut board = defaults::empty_project()
        .stocks
        .into_iter()
        .find(|s| s.material_id == "poplar")
        .unwrap();
    board.price_unit = PriceUnit::BoardFoot;
    board.price_cents = Some(1000);
    board.package_quantity = 100;
    app.session.project.stocks.push(board);
    let mut part = app.session.design.parts[0].clone();
    part.id = "frame-rail".into();
    part.name = "Frame rail".into();
    part.material_id = "poplar".into();
    part.width = Length::whole(2);
    part.finished_width = part.width;
    app.session.design.parts = vec![part];
    app.session.design.hardware.clear();
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("1 board"), "{text}");
    assert!(!text.contains("100 boards"));
    assert!(text.contains("Poplar"));
    assert!(
        text.contains("measured "),
        "The simple hardwood card identifies measured board dimensions: {text}"
    );
}

#[test]
fn cutting_view_groups_raw_blanks_before_stock_layouts() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "workshop.tab.cutting");
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("Raw blank schedule"), "{text}");
    assert!(text.contains("Cabinet side"), "{text}");
    assert!(!text.contains("Stock layouts by stock size"), "{text}");
    click(&ctx, &mut app, "blank.labels.panel");
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("B01-P01"), "{text}");
    let map = app
        .widget_rects
        .keys()
        .find(|key| key.starts_with("blank.map.panel."))
        .unwrap()
        .clone();
    click(&ctx, &mut app, &map);

    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("Stock layouts by stock size"), "{text}");
    assert!(text.contains("Raw blank yield"), "{text}");
    assert!(!text.contains("Executable cutting sequence"), "{text}");
    assert!(text.contains("Blank labels on this map"), "{text}");
    click(&ctx, &mut app, "cutting.tab.unreleased");
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("No unresolved blanks"), "{text}");
}

#[test]
fn later_map_link_brings_its_heading_into_view_after_first_layout() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.project.stocks[0].width = Length::whole(24);
    app.session.project.stocks[0].length = Length::whole(24);
    app.session.design.parts[0].width = Length::whole(20);
    app.session.design.parts[0].quantity = 8;
    app.session.design.hardware.clear();
    let before = app.session.project.clone();
    let cuts = cabinet_designer::cutting::optimize(&app.session.project, &app.session.design);
    assert_eq!(cuts.sheets.len(), 8);
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "workshop.tab.cutting");
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    click(&ctx, &mut app, "blank.labels.panel");
    for target in [
        cuts.sheets.last().unwrap().id.clone(),
        cuts.sheets[3].id.clone(),
    ] {
        click(&ctx, &mut app, "cutting.tab.blanks");
        click(&ctx, &mut app, &format!("blank.map.panel.{target}"));
        for _ in 0..30 {
            frame(&ctx, &mut app, vec![]);
        }
        let map = app.widget_rects[&format!("cutting.map.{target}")];
        assert!(
            app.widget_rects["cutting.viewport"]
                .expand(1.)
                .contains_rect(map),
            "Linked map is not fully visible: {map:?}"
        );
    }
    assert_eq!(app.session.project, before);
}

#[test]
fn a_material_contributor_map_opens_the_same_target_in_workshop() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    for _ in 0..5 {
        frame(&ctx, &mut app, vec![]);
    }
    open_advanced_purchasing(&ctx, &mut app);
    let stock = app.session.project.stocks[0].id.clone();
    let before = app.session.project.clone();
    click_visible(&ctx, &mut app, &format!("purchase.references.{stock}"));
    let references = frame(&ctx, &mut app, vec![]);
    let key = app
        .widget_rects
        .keys()
        .find(|k| k.starts_with(&format!("purchase.map.{stock}.")))
        .unwrap_or_else(|| panic!("No advanced cutting map link was rendered; visible references: {references}; keys: {:?}", app.widget_rects.keys().collect::<Vec<_>>()))
        .clone();
    let map = key
        .strip_prefix(&format!("purchase.map.{stock}."))
        .unwrap()
        .to_owned();
    click_visible(&ctx, &mut app, &key);
    for _ in 0..20 {
        frame(&ctx, &mut app, vec![]);
    }
    assert_eq!(app.destination, Destination::Plans);
    assert_eq!(app.workshop_tab, cabinet_designer::ui::WorkshopTab::Cutting);
    assert!(app.widget_rects.contains_key(&format!("cutting.map.{map}")));
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("Cut list for") && text.contains("Our house"));
    assert_eq!(app.session.project, before);
}

#[test]
fn bom_names_each_item_and_explains_the_parts_it_supports_without_changing_the_project() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session
        .project
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap()
        .price_unit = PriceUnit::Each;
    app.session
        .project
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap()
        .package_quantity = 1;
    app.session.design.parts[0].role = "case-side".into();
    let mut panel = app.session.design.parts[0].clone();
    panel.id = "door-panel".into();
    panel.name = "door panel".into();
    panel.role = "front-panel".into();
    app.session.design.parts.push(panel);
    let before = app.session.project.clone();
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    let text = frame(&ctx, &mut app, vec![]);
    assert!(
        text.contains("Item / specification") && text.contains("To buy"),
        "{text}"
    );
    assert!(
        text.contains("Carcasses") && text.contains("Door panels"),
        "{text}"
    );
    assert!(
        text.contains("Door hinges") && text.contains("4 each"),
        "{text}"
    );
    let hardware = before
        .hardware
        .iter()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap();
    assert!(
        text.contains(&hardware.name),
        "The BOM must name the product beside its quantity: {text}"
    );
    assert!(!text.contains("configured units"), "{text}");
    let details_key = format!("shopping.details.{}", hardware.id);
    click_visible(&ctx, &mut app, &details_key);
    let text = frame(&ctx, &mut app, vec![]);
    assert!(
        text.contains("Required 4.00 each") && text.contains("still to order 4.00 each"),
        "{text}"
    );
    let close_key = format!("shopping.details.close.{}", hardware.id);
    click_visible(&ctx, &mut app, &close_key);
    assert_eq!(app.session.project, before);
}
