#![cfg(feature = "gui")]
use crate::{
    defaults,
    measure::Length,
    model::*,
    ui::{DesignerApp, Destination, Workspace},
};
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) -> String {
    frame_at(ctx, app, events, Vec2::new(1600., 1000.))
}
fn frame_at(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>, size: Vec2) -> String {
    let mut text = raw_frame_at(ctx, app, events, size);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while app.report_work_pending() {
        assert!(
            std::time::Instant::now() < deadline,
            "shopping report did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
        text = raw_frame_at(ctx, app, vec![], size);
    }
    if text.contains("Preparing this report") {
        text = raw_frame_at(ctx, app, vec![], size);
    }
    text
}
fn raw_frame_at(
    ctx: &egui::Context,
    app: &mut DesignerApp,
    events: Vec<Event>,
    size: Vec2,
) -> String {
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
    click(ctx, app, "file.menu");
    click(ctx, app, "tools.advanced");
    click(ctx, app, "shopping.records");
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
    let mut p = defaults::legacy_project();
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
            finished_thickness: None,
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
    assert!(text.contains("$100.00 / package of 2 sheets"), "{text}");
    assert!(text.contains("$12.00 / package of 3 pairs"), "{text}");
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
    let mut board = defaults::legacy_project()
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
    assert!(text.contains("Batch cut list"), "{text}");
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
    assert!(text.contains("Each rectangle is one piece"), "{text}");
    assert!(text.contains("Sheet area used"), "{text}");
    assert!(!text.contains("Executable cutting sequence"), "{text}");
    assert!(text.contains("Pieces on this sheet / board"), "{text}");
    click(&ctx, &mut app, "cutting.tab.unreleased");
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("No excluded pieces"), "{text}");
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
    let cuts = crate::cutting::optimize(&app.session.project, &app.session.design);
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
    assert_eq!(app.workshop_tab, crate::ui::WorkshopTab::Cutting);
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
        text.contains("MATERIAL / SPECIFICATION") && text.contains("BUY"),
        "{text}"
    );
    assert!(
        text.contains("Cabinet boxes") && text.contains("Door panels"),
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

fn edit_price(ctx: &egui::Context, app: &mut DesignerApp, key: &str, value: &str) {
    for _ in 0..12 {
        frame(ctx, app, vec![]);
        let Some(rect) = app.widget_rects.get(key).copied() else {
            break;
        };
        let Some(view) = app
            .widget_rects
            .get("shopping.prices.viewport")
            .or_else(|| app.widget_rects.get("shopping.viewport"))
            .copied()
        else {
            break;
        };
        if view.contains(rect.center()) {
            break;
        }
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if rect.center().y > view.bottom() {
                            -200.
                        } else {
                            200.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    click(ctx, app, key);
    frame(
        ctx,
        app,
        vec![
            Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
            },
            if value.is_empty() {
                Event::Key {
                    key: egui::Key::Backspace,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }
            } else {
                Event::Text(value.into())
            },
            Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(ctx, app, vec![]);
}

fn reveal_shopping(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    for _ in 0..20 {
        frame(ctx, app, vec![]);
        let rect = app.widget_rects[key];
        let view = app.widget_rects["shopping.viewport"];
        if view.contains(rect.center()) {
            return;
        }
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if rect.center().y > view.bottom() {
                            -160.
                        } else {
                            160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn shopping_uses_the_whole_window_and_actual_scope_art_with_readable_totals_at_both_sizes() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        app.set_view_for_capture("elevation");
        app.destination = Destination::Shopping;
        let before = app.session.project.clone();
        let selected = app.cabinet_id.clone();
        let mut text = String::new();
        for _ in 0..5 {
            text = frame_at(&ctx, &mut app, vec![], size);
        }
        assert!(
            text.contains("Your shopping list")
                && text.contains("BUY")
                && text.contains("MATERIAL / SPECIFICATION"),
            "{text}"
        );
        assert!(
            !app.widget_rects.contains_key("details.viewport"),
            "The inherited cabinet editor must not occupy Shopping"
        );
        assert!(app.widget_rects["shopping.viewport"].width() > size.x - 40.);
        assert!(app.widget_rects["shopping.summary"].right() <= size.x);
        assert!(app.widget_rects["shopping.print"].right() <= size.x);
        assert!(app.widget_rects["project.catalog"].right() <= size.x);
        assert!(
            !app.widget_rects["shopping.total.sheets"].intersects(
                app.widget_rects
                    .get("shopping.total.hardwood")
                    .copied()
                    .unwrap()
            )
        );
        assert!(app.widget_rects.contains_key("shopping.icon.group.0"));
        assert!(app.widget_rects.contains_key("shopping.icon.group.2"));
        assert_eq!(app.session.project, before);
        assert_eq!(app.cabinet_id, selected);
        app.session.project.name =
            "A whole house with descriptive cabinetry and material names for a narrow window "
                .repeat(3);
        app.session.project.materials[0].name =
            "Plywood with a deliberately long supplier finish and grade description ".repeat(3);
        app.session.project.revision += 1;
        for _ in 0..5 {
            frame_at(&ctx, &mut app, vec![], size);
        }
        for key in [
            "scope.selector",
            "shopping.summary",
            "shopping.group.0",
            "shopping.total.cost",
        ] {
            assert!(
                app.widget_rects[key].right() <= size.x,
                "{key} overflowed at {size:?}: {:?}",
                app.widget_rects[key]
            );
        }
        app.session.project = before.clone();
        frame_at(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            size,
        );
        assert_eq!(
            app.session.project, before,
            "Shopping selection is not a cabinet deletion context"
        );
    }
}

#[test]
fn shopping_row_price_edit_preserves_units_geometry_and_history_and_rejects_invalid_text() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    app.session.project.cabinet_mut("base").unwrap().sections[0].fronts =
        vec![Front::new(FrontKind::DoorPair)];
    app.session.design = crate::application::calculate_safely(&app.session.project);
    let h = app
        .session
        .project
        .hardware
        .iter()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap()
        .clone();
    let before = app.session.project.clone();
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    reveal_shopping(&ctx, &mut app, &format!("shopping.details.{}", h.id));
    click_visible(&ctx, &mut app, &format!("shopping.details.{}", h.id));
    let key = format!("shopping.price.hardware.{}", h.id);
    edit_price(&ctx, &mut app, &key, "18.75");
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("$ / package of 3 pairs"), "{text}");
    let changed = app.session.project.hardware_item(&h.id).unwrap();
    assert_eq!(changed.price_cents, Some(1875));
    assert_eq!(changed.package_quantity, 3);
    assert_eq!(changed.price_unit, PriceUnit::Pair);
    assert_eq!(app.session.project.rooms, before.rooms);
    assert!(app.session.undo());
    assert_eq!(app.session.project.hardware_item(&h.id).unwrap(), &h);
    assert!(app.session.redo());
    assert_eq!(
        app.session
            .project
            .hardware_item(&h.id)
            .unwrap()
            .price_cents,
        Some(1875)
    );
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let accepted = app.session.project.clone();
    edit_price(&ctx, &mut app, &key, "-4");
    assert_eq!(app.session.project, accepted);
    let text = frame(&ctx, &mut app, vec![]);
    assert!(text.contains("nonnegative price"), "{text}");
    edit_price(&ctx, &mut app, &key, "0");
    assert_eq!(
        app.session
            .project
            .hardware_item(&h.id)
            .unwrap()
            .price_cents,
        Some(0)
    );
    edit_price(&ctx, &mut app, &key, "");
    assert_eq!(
        app.session
            .project
            .hardware_item(&h.id)
            .unwrap()
            .price_cents,
        None
    );
    let reopened =
        crate::persistence::parse_project(&serde_json::to_string(&app.session.project).unwrap())
            .unwrap();
    assert_eq!(reopened, app.session.project);
}

#[test]
fn materials_prices_dialog_edits_existing_offers_without_opening_construction_properties() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let before = app.session.project.clone();
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![]);
    }
    click(&ctx, &mut app, "project.catalog");
    assert!(!app.widget_rects.contains_key("details.viewport"));
    let stock = app.session.project.stocks[0].id.clone();
    edit_price(
        &ctx,
        &mut app,
        &format!("shopping.price.stock.{stock}"),
        "125",
    );
    assert_eq!(
        app.session
            .project
            .stocks
            .iter()
            .find(|s| s.id == stock)
            .unwrap()
            .price_cents,
        Some(12500)
    );
    assert_eq!(app.session.project.rooms, before.rooms);
    click(&ctx, &mut app, "shopping.prices.close");
    assert!(!app.widget_rects.contains_key("shopping.prices.close"));
}

#[test]
fn an_empty_shopping_list_guides_design_without_negative_zero_or_a_free_build_estimate() {
    let ctx = egui::Context::default();
    let mut app = DesignerApp::new(
        defaults::legacy_project(),
        Some(std::env::temp_dir().join(format!("empty-shopping-{}.json", new_id("ui")))),
    );
    app.session.path = None;
    app.destination = Destination::Shopping;
    app.workspace = Workspace::Purchases;
    let before = app.session.project.clone();
    let mut text = String::new();
    for _ in 0..4 {
        text = frame(&ctx, &mut app, vec![]);
    }
    assert!(
        text.contains("0 sheets") && text.contains("0.00 board ft"),
        "{text}"
    );
    assert!(!text.contains("-0") && !text.contains("$0.00"), "{text}");
    assert!(
        text.contains("Add cabinets to calculate")
            && text.contains("Your shopping list starts with your design"),
        "{text}"
    );
    assert_eq!(app.session.project, before);
}
