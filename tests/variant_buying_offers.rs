//! #61 actual-input contract. Reuse the stock fields and Session/report seam.
//! New observation keys (real controls, not mutation APIs):
//! catalog.variant.N.offers opens the selected accepted physical variant;
//! stock.apply / stock.cancel are the contextual draft footer;
//! price.ID.known, .amount, .quantity and .unit.option.package expose the
//! existing price checkbox, numeric inputs and selling-unit option.
//! Numeric inputs must support keyboard entry (including DragValue double-click).
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::{Event, Modifiers, PointerButton, Vec2};
use input::Harness;
use sawdraft::{application::Session, defaults, measure::Length, model::*};
const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.currency = "CAD".into();
    let mut run = Run::new("Buying", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("one", "0"), ("two", "40")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.width = l("30");
        c.height = l("36");
        c.depth = l("24");
        c.offset = l(offset);
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    let mut variants = vec![];
    for (id, nominal, actual) in [("wood-case", "3/4", "23/32"), ("wood-back", "1/4", "7/32")] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = id.into();
        m.name = "Identical wood label".into();
        m.nominal = nominal.into();
        m.thickness = l(actual);
        let mut s = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply34")
            .unwrap()
            .clone();
        s.id = format!("offer-{id}");
        s.material_id = id.into();
        s.name = "Identical offer label".into();
        s.width = l("48");
        s.length = l("96");
        s.price_cents = None;
        s.price_unit = PriceUnit::Each;
        s.package_quantity = 1;
        s.existing = false;
        s.available = None;
        p.materials.push(m);
        p.stocks.push(s);
        variants.push(PlywoodVariant {
            nominal_thickness: l(nominal),
            material_id: id.into(),
        });
    }
    p.plywood_families.push(PlywoodFamily {
        id: "wood".into(),
        name: "Wood".into(),
        variants,
        appearance: None,
    });
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("wood".into()),
        ..Default::default()
    });
    p
}
fn accept(h: &mut Harness, p: Project) {
    let preview = h.app.session.preview_project(p);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    h.app.session.apply(preview).unwrap();
}
fn click(h: &mut Harness, key: &str) {
    h.settle();
    // Stock fields share Project settings' scrolling body, footer stays fixed.
    if key != "stock.apply" && key != "stock.cancel" && key != "setup.close" {
        for _ in 0..40 {
            let r = *h
                .app
                .widget_rects
                .get(key)
                .unwrap_or_else(|| panic!("Missing contextual offer control: {key}"));
            let Some(v) = h.app.widget_rects.get("setup.viewport").copied() else {
                break;
            };
            if v.contains(r.center()) {
                break;
            }
            h.frame(vec![
                Event::PointerMoved(v.center()),
                Event::MouseWheel {
                    unit: eframe::egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., if r.center().y < v.top() { 140. } else { -140. }),
                    modifiers: Modifiers::NONE,
                },
            ]);
            h.settle();
        }
    }
    h.click(key);
}
fn edit(h: &mut Harness, key: &str, value: &str) {
    click(h, key);
    h.edit(key, value);
}
fn number(h: &mut Harness, key: &str, value: &str) {
    click(h, key);
    let pos = h.app.widget_rects[key].center();
    for _ in 0..2 {
        for pressed in [true, false] {
            h.frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
    }
    h.frame(vec![
        Event::Key {
            key: eframe::egui::Key::A,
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
    ]);
    h.frame(vec![Event::Key {
        key: eframe::egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
}
fn repair(h: &mut Harness, key: &str) {
    h.click("file.menu");
    h.click("settings.project");
    h.click("setup.tab.0");
    h.click("settings.material.choices");
    let start = std::time::Instant::now();
    while !h.app.widget_rects.contains_key(key) {
        h.settle();
        assert!(start.elapsed().as_secs() < 15, "Missing repair: {key}");
        std::thread::yield_now();
    }
    h.click(key);
}
fn route(h: &mut Harness, index: usize) {
    h.click("setup.tab.0");
    h.click("project.materials");
    h.select("wood");
    click(h, &format!("catalog.variant.{index}.offers"));
}
fn offer<'a>(p: &'a Project, id: &str) -> &'a Stock {
    p.stocks.iter().find(|s| s.id == id).unwrap()
}
fn new_id(h: &mut Harness, old: &Project) -> String {
    h.settle();
    h.app
        .widget_rects
        .keys()
        .filter_map(|k| k.strip_prefix("catalog.stock.")?.strip_suffix(".name"))
        .find(|id| !old.stocks.iter().any(|s| s.id == *id))
        .expect("new draft offer exposes reused name input")
        .to_owned()
}
#[test]
fn repair_add_buffers_two_sizes_and_exact_thickness_ids() {
    for size in SIZES {
        let mut p = fixture();
        p.stocks.retain(|s| s.material_id != "wood-case");
        let mut h = Harness::new(size, p.clone());
        repair(&mut h, "plywood.repair.offer.wood-case");
        assert_eq!(
            h.app.session.project(),
            &p,
            "repair navigation must not create offers"
        );
        click(&mut h, "stock.add");
        assert_eq!(
            h.app.session.project(),
            &p,
            "Add offer must remain a draft until Apply"
        );
        let a = new_id(&mut h, &p);
        edit(&mut h, &format!("catalog.stock.{a}.name"), "4 by 8");
        edit(&mut h, &format!("stock.{a}.width"), "48");
        edit(&mut h, &format!("stock.{a}.length"), "96");
        click(&mut h, "stock.add");
        let b = new_id(&mut h, &p);
        assert_ne!(a, b);
        edit(&mut h, &format!("catalog.stock.{b}.name"), "5 by 10");
        edit(&mut h, &format!("stock.{b}.width"), "60");
        edit(&mut h, &format!("stock.{b}.length"), "120");
        click(&mut h, &format!("price.{b}.known"));
        assert_eq!(h.app.session.project(), &p);
        click(&mut h, "stock.apply");
        let accepted = h.app.session.project().clone();
        let offers: Vec<_> = accepted
            .stocks
            .iter()
            .filter(|s| s.material_id == "wood-case")
            .collect();
        assert_eq!(offers.len(), 2);
        assert_eq!(
            (
                offer(&accepted, &a).width,
                offer(&accepted, &a).length,
                offer(&accepted, &a).price_cents
            ),
            (l("48"), l("96"), None)
        );
        assert_eq!(
            (
                offer(&accepted, &b).width,
                offer(&accepted, &b).length,
                offer(&accepted, &b).price_cents
            ),
            (l("60"), l("120"), Some(0))
        );
        let mut expected = p.clone();
        expected.stocks.extend(offers.into_iter().cloned());
        expected.revision = accepted.revision;
        assert_eq!(
            accepted, expected,
            "only target offers may change, never cabinet overrides"
        );
        assert_eq!(h.saved(), accepted);
        route(&mut h, 1);
        click(&mut h, "stock.add");
        let back = new_id(&mut h, &accepted);
        click(&mut h, &format!("price.{back}.known"));
        number(&mut h, &format!("price.{back}.amount"), "42.75");
        click(&mut h, "stock.apply");
        assert_eq!(
            offer(h.app.session.project(), &back).material_id,
            "wood-back"
        );
        assert_eq!(
            offer(h.app.session.project(), &back).price_cents,
            Some(4275)
        );
        for id in [&a, &b, "offer-wood-back"] {
            assert_eq!(offer(h.app.session.project(), id), offer(&accepted, id));
        }
        let before_cancel = h.app.session.project().clone();
        route(&mut h, 0);
        click(&mut h, "stock.add");
        click(&mut h, "stock.cancel");
        assert_eq!(
            h.app.session.project(),
            &before_cancel,
            "Cancel discards added offers too"
        );
    }
}
#[test]
fn edits_cancel_and_prices_flow_to_shared_purchasing() {
    let source = Session::new(fixture()).report_source();
    let c = source.calculations().unwrap();
    let line = c
        .estimate
        .lines
        .iter()
        .find(|l| l.id == "offer-wood-case")
        .unwrap();
    assert_eq!(
        (line.required, line.purchase_quantity),
        (2., 2),
        "independently packed fixture requires two shared case sheets"
    );
    for size in SIZES {
        let p = fixture();
        let mut h = Harness::new(size, p.clone());
        repair(&mut h, "plywood.repair.price.offer-wood-case");
        edit(&mut h, "stock.offer-wood-case.width", "60");
        assert_eq!(
            h.app.session.project(),
            &p,
            "Editing dimensions must remain a draft until Apply"
        );
        click(&mut h, "stock.cancel");
        assert_eq!(h.app.session.project(), &p);
        for (input, cents) in [
            (None, None),
            (Some("0"), Some(0)),
            (Some("65.25"), Some(6525)),
            (None, None),
        ] {
            route(&mut h, 0);
            click(&mut h, "catalog.stock.offer-wood-case.open");
            let was_known = offer(h.app.session.project(), "offer-wood-case")
                .price_cents
                .is_some();
            if was_known != input.is_some() {
                click(&mut h, "price.offer-wood-case.known");
            }
            if let Some(value) = input {
                number(&mut h, "price.offer-wood-case.amount", value);
            }
            click(&mut h, "price.offer-wood-case.unit");
            h.click("price.offer-wood-case.unit.option.package");
            number(&mut h, "price.offer-wood-case.quantity", "2");
            assert!(
                h.settle().contains("CAD"),
                "show the project's currency, not an ambiguous dollar symbol"
            );
            click(&mut h, "stock.apply");
            let s = offer(h.app.session.project(), "offer-wood-case");
            assert_eq!(
                (s.price_cents, s.price_unit, s.package_quantity),
                (cents, PriceUnit::Package, 2)
            );
            assert_eq!(s.width, l("48"), "canceled width must not leak");
            let report = h.app.session.report_source();
            let c = report.calculations().unwrap();
            let line = c
                .estimate
                .lines
                .iter()
                .find(|l| l.id == "offer-wood-case")
                .unwrap();
            // Two open 30 x 36 x 24 uppers: four 23.25 x 36 sides
            // plus four 28.5625 x 23.25 horizontals alone exceed 6000 sq in,
            // so one 4608 sq in sheet cannot suffice. Each cabinet fits a
            // 48 x 96 sheet (two sides across, horizontals and rails below).
            // Two required sheets buy one package of two, at one package price.
            assert_eq!(
                (line.required, line.purchase_quantity, line.billed_quantity),
                (2., 1, 1.)
            );
            assert_eq!(
                (line.unit_price_cents, line.purchase_cost_cents),
                (cents, cents)
            );
            for id in ["one", "two"] {
                assert!(
                    report
                        .design()
                        .parts
                        .iter()
                        .any(|p| p.cabinet_id == id && p.material_id == "wood-case")
                );
            }
            assert_eq!(
                offer(h.app.session.project(), "offer-wood-back"),
                offer(&p, "offer-wood-back")
            );
            assert_eq!(h.app.session.project().rooms, p.rooms);
        }
    }
}
#[test]
fn contextual_remove_is_buffered_and_preserves_owned_stock_guards() {
    for size in SIZES {
        let mut p = fixture();
        let mut unused = offer(&p, "offer-wood-case").clone();
        unused.id = "unused-offer".into();
        unused.width = l("1");
        unused.length = l("1");
        p.stocks.push(unused);
        let mut h = Harness::new(size, p.clone());
        repair(&mut h, "plywood.repair.price.offer-wood-case");
        click(&mut h, "catalog.stock.unused-offer.open");
        click(&mut h, "catalog.stock.unused-offer.remove");
        assert!(
            h.app.widget_rects.contains_key("stock.cancel"),
            "Contextual Remove must stay in the Apply/Cancel editor"
        );
        assert_eq!(h.app.session.project(), &p);
        click(&mut h, "stock.cancel");
        assert_eq!(h.app.session.project(), &p);
        route(&mut h, 0);
        click(&mut h, "catalog.stock.offer-wood-case.open");
        click(&mut h, "catalog.stock.unused-offer.open");
        click(&mut h, "catalog.stock.unused-offer.remove");
        click(&mut h, "stock.apply");
        assert!(
            !h.app
                .session
                .project()
                .stocks
                .iter()
                .any(|s| s.id == "unused-offer")
        );
        assert_eq!(
            offer(h.app.session.project(), "offer-wood-back"),
            offer(&p, "offer-wood-back")
        );
        let before_guard = h.app.session.project().clone();
        route(&mut h, 0);
        click(&mut h, "catalog.stock.offer-wood-case.open");
        click(&mut h, "catalog.stock.offer-wood-case.remove");
        assert!(
            h.app
                .widget_rects
                .contains_key("catalog.stock.offer-wood-case.remove.reason"),
            "a cutting-map offer retains the existing removal guard"
        );
        click(&mut h, "stock.cancel");
        assert_eq!(h.app.session.project(), &before_guard);
        let mut owned = h.app.session.project().clone();
        let mut stock = offer(&p, "unused-offer").clone();
        stock.existing = true;
        stock.available = Some(1);
        owned.stocks.push(stock);
        accept(&mut h, owned);
        let before = h.app.session.project().clone();
        route(&mut h, 0);
        click(&mut h, "catalog.stock.offer-wood-case.open");
        click(&mut h, "catalog.stock.unused-offer.open");
        click(&mut h, "catalog.stock.unused-offer.remove");
        assert_eq!(h.app.session.project(), &before);
        assert!(
            h.app
                .widget_rects
                .contains_key("catalog.stock.unused-offer.remove.reason"),
            "owned stock removal must explain its guard"
        );
        click(&mut h, "stock.cancel");
        assert_eq!(h.app.session.project(), &before);
    }
}
#[test]
fn configured_variant_route_rebases_and_discards_closed_or_replaced_drafts() {
    for size in SIZES {
        let mut p = fixture();
        for s in &mut p.stocks {
            s.price_cents = Some(1000);
        }
        let mut h = Harness::new(size, p.clone());
        h.open();
        h.select("wood");
        click(&mut h, "catalog.variant.0.offers");
        assert_eq!(
            h.app.session.project(),
            &p,
            "configured variants remain browsable without diagnostics"
        );
        assert!(
            !h.app
                .widget_rects
                .contains_key("catalog.stock.offer-wood-back.open"),
            "filter by physical ID despite identical names"
        );
        click(&mut h, "catalog.stock.offer-wood-case.open");
        edit(
            &mut h,
            "catalog.stock.offer-wood-case.name",
            "Accepted case offer",
        );
        let mut latest = h.app.session.project().clone();
        latest.name = "Unrelated accepted project rename".into();
        latest
            .stocks
            .iter_mut()
            .find(|s| s.id == "offer-wood-back")
            .unwrap()
            .price_cents = Some(12345);
        accept(&mut h, latest);
        click(&mut h, "stock.apply");
        assert_eq!(
            h.app.session.project().name,
            "Unrelated accepted project rename"
        );
        assert_eq!(
            offer(h.app.session.project(), "offer-wood-back").price_cents,
            Some(12345)
        );
        assert_eq!(
            offer(h.app.session.project(), "offer-wood-case").name,
            "Accepted case offer"
        );
        let accepted = h.app.session.project().clone();
        route(&mut h, 0);
        click(&mut h, "catalog.stock.offer-wood-case.open");
        edit(&mut h, "stock.offer-wood-case.width", "60");
        click(&mut h, "setup.close");
        assert_eq!(h.app.session.project(), &accepted);
        h.open();
        h.select("wood");
        click(&mut h, "catalog.variant.0.offers");
        click(&mut h, "stock.apply");
        assert_eq!(
            h.app.session.project(),
            &accepted,
            "Done must discard contextual edits"
        );
        route(&mut h, 0);
        click(&mut h, "catalog.stock.offer-wood-case.open");
        edit(&mut h, "stock.offer-wood-case.length", "120");
        let mut replacement = accepted.clone();
        replacement.name = "Replacement session".into();
        h.app.session = Session::new(replacement.clone());
        h.settle();
        if h.app.widget_rects.contains_key("stock.apply") {
            click(&mut h, "stock.apply");
        }
        assert_eq!(
            h.app.session.project(),
            &replacement,
            "a prior session's draft cannot be accepted into its replacement"
        );
    }
}
