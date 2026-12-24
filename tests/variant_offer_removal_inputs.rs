//! Buffered removal must discard only the removed offer's input obligations.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::Vec2;
use input::Harness;
use sawdraft::{defaults, model::*};

#[test]
fn removing_invalid_offer_preserves_surviving_edits_and_errors() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        for survivor_invalid in [false, true] {
            let mut p = defaults::legacy_project();
            let mut survivor = p
                .stocks
                .iter()
                .find(|s| s.material_id == "ply34")
                .unwrap()
                .clone();
            survivor.id = "survivor".into();
            let mut removed = survivor.clone();
            removed.id = "removed".into();
            removed.width = "1".parse().unwrap();
            removed.length = "1".parse().unwrap();
            p.stocks.extend([survivor, removed]);
            p.plywood_families.push(PlywoodFamily {
                id: "wood".into(),
                name: "Wood".into(),
                appearance: None,
                variants: vec![PlywoodVariant {
                    nominal_thickness: "3/4".parse().unwrap(),
                    material_id: "ply34".into(),
                }],
            });
            let mut h = Harness::new(size, p.clone());
            h.open();
            h.select("wood");
            h.click("catalog.variant.0.offers");
            h.click("catalog.stock.survivor.open");
            h.edit("catalog.stock.survivor.name", "Valid surviving edit");
            if survivor_invalid {
                h.edit("stock.survivor.width", "abc");
                assert!(
                    h.app
                        .widget_rects
                        .contains_key("error.stock.survivor.width")
                );
            }
            h.click("catalog.stock.removed.open");
            h.edit("stock.removed.width", "abc");
            assert!(h.app.widget_rects.contains_key("error.stock.removed.width"));
            h.click("catalog.stock.removed.remove");
            // Newly added offers take the other removal branch (no accepted baseline).
            h.click("stock.add");
            let added = h
                .app
                .widget_rects
                .keys()
                .filter_map(|key| key.strip_prefix("catalog.stock.")?.strip_suffix(".name"))
                .find(|id| !p.stocks.iter().any(|stock| stock.id == *id))
                .unwrap()
                .to_owned();
            h.edit(&format!("stock.{added}.width"), "abc");
            assert!(
                h.app
                    .widget_rects
                    .contains_key(&format!("error.stock.{added}.width"))
            );
            h.click(&format!("catalog.stock.{added}.remove"));
            assert_eq!(h.app.session.project(), &p, "removal is buffered");
            h.click("stock.apply");
            if survivor_invalid {
                assert_eq!(
                    h.app.session.project(),
                    &p,
                    "surviving invalid input must still block Apply"
                );
                h.click("catalog.stock.survivor.open");
                assert!(
                    h.app
                        .widget_rects
                        .contains_key("error.stock.survivor.width")
                );
                h.edit("stock.survivor.width", "48");
                h.click("stock.apply");
            }
            let accepted = h.app.session.project();
            assert!(
                !accepted.stocks.iter().any(|s| s.id == "removed"),
                "removed offer's invalid input must not strand Apply"
            );
            assert_eq!(
                accepted
                    .stocks
                    .iter()
                    .find(|s| s.id == "survivor")
                    .unwrap()
                    .name,
                "Valid surviving edit"
            );
            let mut expected = p.clone();
            expected.stocks.retain(|s| s.id != "removed");
            expected
                .stocks
                .iter_mut()
                .find(|s| s.id == "survivor")
                .unwrap()
                .name = "Valid surviving edit".into();
            expected.revision = accepted.revision;
            assert_eq!(accepted, &expected);
            assert_eq!(h.saved(), expected);
        }
    }
}
