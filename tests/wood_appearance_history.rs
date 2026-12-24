#![cfg(feature = "gui")]
#[path = "support/plywood_catalog_ui.rs"]
#[allow(dead_code)]
mod support;

#[test]
fn open_family_color_refreshes_after_undo_without_reselection() {
    let mut h = support::Harness::new(eframe::egui::Vec2::new(1000., 700.), 1);
    h.open();
    h.select("family-00");
    h.edit("catalog.family.appearance", "#76543B");
    h.click("catalog.family.apply");
    assert!(h.app.session.undo());
    h.settle();
    h.edit("catalog.family.name", "Renamed after undo");
    h.click("catalog.family.apply");
    assert!(h.saved().plywood_families[0].appearance.is_none());
}
