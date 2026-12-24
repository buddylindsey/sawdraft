#![cfg(feature = "gui")]
#[path = "support/plywood_catalog_ui.rs"]
mod support;
use eframe::egui::Vec2;
use sawdraft::{model::*, persistence};
use support::Harness;

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

#[test]
fn create_measured_variant_without_buying_details_autosaves_exact_catalog() {
    for size in SIZES {
        let mut h = Harness::new(size, 0);
        let before = h.app.session.project().clone();
        let design = serde_json::to_value(h.app.session.design()).unwrap();
        h.open();
        h.click("catalog.family.add");
        h.edit("catalog.family.name", "My custom plywood family");
        h.variant(0, "3/4", "23/32");
        assert_eq!(
            h.app.session.project(),
            &before,
            "family edits must remain drafts until Apply"
        );
        assert_eq!(h.saved(), before, "drafts must not reach the saved file");
        h.click("catalog.family.apply");
        let accepted = h.app.session.project().clone();
        assert_eq!(accepted.plywood_families.len(), 1);
        let f = &accepted.plywood_families[0];
        assert_eq!(f.name, "My custom plywood family");
        assert!(!f.id.is_empty());
        assert_eq!(
            f.variants,
            vec![PlywoodVariant {
                nominal_thickness: l("3/4"),
                material_id: "shop-ply".into()
            }]
        );
        // 23/32 inch = 0.71875 inch = 18.25625 mm, independently worked.
        assert_eq!(
            accepted.material("shop-ply").unwrap().thickness,
            l("18.25625 mm")
        );
        assert_eq!(
            accepted.material("shop-ply").unwrap().nominal,
            "Unspecified shop label"
        );
        assert!(f.appearance.is_none());
        assert!(accepted.plywood_defaults.is_none());
        assert_eq!(
            accepted.stocks, before.stocks,
            "no mandatory offers or invented prices"
        );
        assert!(!accepted.stocks.iter().any(|s| s.material_id == "shop-ply"));
        assert_eq!(accepted.profiles, before.profiles);
        assert_eq!(accepted.rooms, before.rooms);
        assert_eq!(
            serde_json::to_value(h.app.session.design()).unwrap(),
            design
        );
        assert_eq!(h.saved(), accepted);
        let id = f.id.clone();
        h.click("setup.close");
        h.open();
        h.select(&id);
        assert!(h.settle().contains("My custom plywood family"));
        assert_eq!(h.app.session.project(), &accepted);
    }
}

#[test]
fn invalid_and_equivalent_nominal_variants_show_actionable_errors_without_accepting() {
    for (nominal, actual, duplicate) in [
        ("0", "23/32", false),
        ("-1/4", "23/32", false),
        ("1/0", "23/32", false),
        ("unknown", "23/32", false),
        ("3/4", "0", false),
        ("3/4", "-1/32", false),
        ("0.75 in", "23/32", true),
        ("19.05 mm", "23/32", true),
    ] {
        let mut h = Harness::new(SIZES[0], 1);
        let before = h.app.session.project().clone();
        h.open();
        h.select("family-00");
        if duplicate {
            h.variant(1, nominal, actual);
        } else {
            h.edit("catalog.variant.0.nominal", nominal);
            h.edit("catalog.variant.0.actual", actual);
        }
        h.click("catalog.family.apply");
        let text = h.settle().to_lowercase();
        assert_eq!(
            h.app.session.project(),
            &before,
            "invalid {nominal}/{actual} was accepted"
        );
        assert!(
            text.contains("thickness") || text.contains("nominal"),
            "identify the invalid field: {text}"
        );
        assert!(
            [
                "enter",
                "positive",
                "duplicate",
                "already",
                "ambiguous",
                "unique",
                "valid",
                "greater than",
                "must"
            ]
            .iter()
            .any(|word| text.contains(word)),
            "explain how to fix the definition: {text}"
        );
        assert!(
            h.app.widget_rects.contains_key("catalog.family.error"),
            "show inline catalog validation"
        );
        assert_eq!(h.saved(), before);
        h.click("catalog.family.cancel");
        // Positive control: a corrected definition can subsequently be accepted.
        h.select("family-00");
        h.edit("catalog.variant.0.nominal", "19.05 mm");
        h.edit("catalog.variant.0.actual", "23/32");
        h.click("catalog.family.apply");
        let p = h.saved();
        assert_eq!(p.plywood_families[0].variants.len(), 1);
        assert_eq!(
            p.plywood_families[0].variants[0].nominal_thickness,
            l("3/4")
        );
        assert_eq!(p.material("shop-ply").unwrap().thickness, l("23/32"));
    }
}

#[test]
fn cancel_and_repeated_browsing_preserve_accepted_profile_project_and_disk() {
    for size in SIZES {
        let mut h = Harness::new(size, 2);
        h.open();
        h.select("family-00");
        h.edit("catalog.family.name", "Accepted family");
        h.click("catalog.family.apply");
        let accepted = h.saved();
        for _ in 0..3 {
            h.select("family-01");
            h.select("family-00");
            h.edit("catalog.family.name", "Discard this rename");
            h.edit("catalog.variant.0.actual", "11/16");
            h.click("catalog.family.cancel");
            assert_eq!(h.app.session.project(), &accepted);
            h.click("catalog.family.add");
            h.edit("catalog.family.name", "Discard this new family");
            h.click("catalog.family.cancel");
            h.click("setup.close");
            h.open();
            h.select("family-00");
            assert!(h.settle().contains("Accepted family"));
            assert_eq!(
                h.app.session.project(),
                &accepted,
                "browsing must not bump revision or alter accepted state"
            );
            assert_eq!(h.saved(), accepted);
        }
        assert_eq!(persistence::load_project(&h.path).unwrap(), accepted);
    }
}

#[test]
fn long_family_list_scrolls_and_keyboard_edits_only_the_selected_family_at_both_sizes() {
    for size in SIZES {
        let mut h = Harness::new(size, 40);
        let before = h.app.session.project().clone();
        h.open();
        h.select("family-39");
        h.edit(
            "catalog.family.name",
            "Last family — keyboard entered long name with custom veneer and measured thickness",
        );
        h.edit("catalog.variant.0.nominal", "19.05 mm");
        assert_eq!(h.app.session.project(), &before);
        h.click("catalog.family.apply");
        let accepted = h.saved();
        assert_eq!(
            accepted.plywood_families[..39],
            before.plywood_families[..39]
        );
        assert_eq!(accepted.plywood_families[39].id, "family-39");
        assert_eq!(
            accepted.plywood_families[39].name,
            "Last family — keyboard entered long name with custom veneer and measured thickness"
        );
        assert_eq!(
            accepted.plywood_families[39].variants[0].nominal_thickness,
            l("3/4")
        );
        h.select("family-00");
        h.select("family-39");
        assert_eq!(h.app.session.project(), &accepted);
        assert_eq!(accepted.materials, before.materials);
        assert_eq!(accepted.profiles, before.profiles);
        assert_eq!(accepted.rooms, before.rooms);
    }
}
