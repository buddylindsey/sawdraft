#![cfg(feature = "gui")]
#[path = "support/plywood_catalog_ui.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{Event, Modifiers, MouseWheelUnit, Vec2};
use sawdraft::model::l;
use support::Harness;

fn reveal(h: &mut Harness, key: &str, viewport: &str) {
    for _ in 0..40 {
        h.settle();
        let target = h.app.widget_rects[key];
        let view = h.app.widget_rects[viewport];
        if view.contains(target.center()) {
            return;
        }
        h.frame(vec![
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if target.center().y < view.top() {
                        160.
                    } else {
                        -160.
                    },
                ),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    panic!("cannot scroll to {key}");
}

fn material_thickness(h: &mut Harness, thickness: &str) {
    reveal(h, "material.select", "setup.viewport");
    h.click("material.select");
    reveal(
        h,
        "material.select.shop-ply",
        "settings.material.details.options",
    );
    h.click("material.select.shop-ply");
    reveal(h, "material.shop-ply.thickness", "setup.viewport");
    h.edit("material.shop-ply.thickness", thickness);
    assert_eq!(
        h.app
            .session
            .project()
            .material("shop-ply")
            .unwrap()
            .thickness,
        l(thickness)
    );
}

#[test]
fn immediate_material_edit_survives_family_only_apply_and_reopen() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut h = Harness::new(size, 1);
        h.open();
        h.select("family-00");
        material_thickness(&mut h, "23/32");
        let before = h.saved();
        h.edit("catalog.family.name", "Renamed after accepted measurement");
        h.click("catalog.family.apply");
        let accepted = h.saved();
        assert_eq!(accepted.materials, before.materials);
        assert_eq!(accepted.profiles, before.profiles);
        assert_eq!(accepted.rooms, before.rooms);
        assert_eq!(
            accepted.plywood_families[0].name,
            "Renamed after accepted measurement"
        );
        h.click("setup.close");
        h.open();
        h.select("family-00");
        assert_eq!(h.app.session.project(), &accepted);
        assert_eq!(h.saved(), accepted);
    }
}

#[test]
fn conflicting_material_edit_rejects_family_draft_and_preserves_saved_measurement() {
    let mut h = Harness::new(Vec2::new(1000., 700.), 1);
    h.open();
    h.select("family-00");
    h.edit("catalog.variant.0.actual", "11/16");
    material_thickness(&mut h, "23/32");
    let accepted = h.saved();
    h.edit("catalog.family.name", "Conflicting draft");
    h.click("catalog.family.apply");
    let text = h.settle();
    assert!(
        text.contains("actual thickness changed in Material details"),
        "{text}"
    );
    assert!(text.contains("Cancel family edits and reselect"), "{text}");
    assert_eq!(h.saved(), accepted);
    h.click("catalog.family.cancel");
    h.select("family-00");
    h.edit("catalog.variant.0.actual", "11/16");
    h.click("catalog.family.apply");
    assert_eq!(
        h.saved().material("shop-ply").unwrap().thickness,
        l("11/16")
    );
}

#[test]
fn accepted_family_apply_refreshes_thickness_baseline_without_reselection() {
    let mut h = Harness::new(Vec2::new(1000., 700.), 1);
    h.open();
    h.select("family-00");
    h.edit("catalog.variant.0.actual", "23/32");
    h.click("catalog.family.apply");
    assert_eq!(
        h.saved().material("shop-ply").unwrap().thickness,
        l("23/32")
    );
    // A second explicit edit must compare against the newly accepted measurement.
    h.edit("catalog.variant.0.actual", "11/16");
    h.click("catalog.family.apply");
    assert_eq!(
        h.saved().material("shop-ply").unwrap().thickness,
        l("11/16")
    );
    // The prior explicit edit must no longer count as dirty after acceptance.
    material_thickness(&mut h, "23/32");
    h.edit("catalog.family.name", "Rename after two applies");
    h.click("catalog.family.apply");
    let accepted = h.saved();
    assert_eq!(accepted.material("shop-ply").unwrap().thickness, l("23/32"));
    assert_eq!(
        accepted.plywood_families[0].name,
        "Rename after two applies"
    );
}
