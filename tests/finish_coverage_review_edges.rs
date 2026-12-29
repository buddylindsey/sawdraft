//! Additional operation-boundary checks for the composed review.
use sawdraft::{
    application::{FinishCoverageFace as Face, Session},
    defaults,
    measure::Length,
    model::*,
};
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].obstacles.clear();
    let mut run = Run::new("Review edges", RunKind::Wall);
    run.length = Length::inch(200, 1);
    run.platform.enabled = false;
    for (id, offset) in [("a", 30), ("b", 100)] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = Length::inch(offset, 1);
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::DecorativePanel;
        c.surfaces.back = Surface::PlainPanel;
        c.finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::LeaveUncovered,
                right: FinishFaceMode::LeaveUncovered,
                back: FinishFaceMode::LeaveUncovered,
            },
            ..Default::default()
        });
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: Length::inch(1, 8),
    });
    p
}
#[test]
fn composed_review_replaces_multiple_owners_but_preserves_unselected_treatments() {
    let mut session = Session::new(fixture());
    let before = session.project().clone();
    let parts = session.design().parts.clone();
    let preview = session
        .preview_finish_coverage_review(&[("a".into(), Face::Left), ("b".into(), Face::Back)])
        .unwrap();
    assert_eq!(session.project(), &before);
    assert_eq!(session.design().parts, parts);
    session.apply(preview).unwrap();
    let p = session.project();
    assert_eq!(p.revision, before.revision + 1);
    assert!(p.finish_panels.as_ref().unwrap().enabled);
    assert_eq!(p.cabinet("a").unwrap().2.surfaces.back, Surface::PlainPanel);
    assert_eq!(
        p.cabinet("b").unwrap().2.surfaces.left,
        Surface::DecorativePanel
    );
    for id in ["a/finish-left", "b/finish-back", "a/end-back", "b/end-left"] {
        assert_eq!(
            session
                .design()
                .parts
                .iter()
                .filter(|part| part.id == id)
                .count(),
            1
        );
    }
    assert!(session.undo());
    assert_eq!(session.design().parts, parts);
    assert!(!session.project().finish_panels.as_ref().unwrap().enabled);
}
#[test]
fn composed_review_rejects_invalid_replacements_and_local_disablement_without_mutation() {
    let mut p = fixture();
    p.cabinet_mut("b")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .enabled = Some(false);
    let session = Session::new(p);
    let before = session.project().clone();
    for (id, face) in [
        ("unknown", Face::Left),
        ("a", Face::Front),
        ("b", Face::Left),
    ] {
        assert!(
            session
                .preview_finish_coverage_review(&[("a".into(), Face::Left), (id.into(), face)])
                .is_err()
        );
        assert_eq!(session.project(), &before);
    }
}
#[cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
#[cfg(feature = "gui")]
#[test]
fn review_names_materials_and_modes_and_explains_unresolved_materials() {
    for (mode, label) in [
        (FinishFaceMode::Auto, "Auto"),
        (FinishFaceMode::Cover, "Cover"),
        (FinishFaceMode::LeaveUncovered, "Leave uncovered"),
    ] {
        for unresolved in [false, true] {
            let mut p = fixture();
            p.cabinet_mut("a")
                .unwrap()
                .finish_panels
                .as_mut()
                .unwrap()
                .faces
                .left = mode;
            let expected_material = if unresolved {
                p.plywood_families.push(PlywoodFamily {
                    id: "missing-variant".into(),
                    name: "Family needing a quarter inch variant".into(),
                    variants: vec![],
                    appearance: None,
                });
                p.finish_panels.as_mut().unwrap().material =
                    PlywoodChoice::FamilyId("missing-variant".into());
                "Unresolved finish material — choose an available finish material in Project settings → Materials".to_owned()
            } else {
                let m = p.material("ply14").unwrap();
                format!("{} (nominal {})", m.name, m.nominal)
            };
            let mut h = input::Harness::new(eframe::egui::Vec2::new(1000., 700.), p);
            let before = h.app.session.project().clone();
            h.click("finish.review.open");
            let text = h.settle();
            assert!(text.contains(&format!("{label} →")), "{text}");
            assert!(
                text.contains(&format!("Finish material: {expected_material}")),
                "{text}"
            );
            assert!(!text.contains("LeaveUncovered"), "{text}");
            h.click("preview.cancel");
            assert_eq!(h.app.session.project(), &before);
        }
    }
}
#[cfg(feature = "gui")]
#[test]
fn stale_review_input_cannot_rebase_or_accept_and_cancel_keeps_the_newer_project() {
    let mut h = input::Harness::new(eframe::egui::Vec2::new(1000., 700.), fixture());
    h.click("finish.review.open");
    let mut newer = h.app.session.project().clone();
    newer.name = "A newer accepted revision".into();
    h.app
        .session
        .apply(h.app.session.preview_project(newer))
        .unwrap();
    let current = h.app.session.project().clone();
    let text = h.settle();
    assert!(text.contains("out of date"));
    h.click("preview.apply");
    assert_eq!(h.app.session.project(), &current);
    h.click("preview.cancel");
    assert_eq!(h.app.session.project(), &current);
    h.click("finish.review.open");
    h.click("preview.apply");
    assert_eq!(h.app.session.project().revision, current.revision + 1);
    assert!(
        h.app
            .session
            .project()
            .finish_panels
            .as_ref()
            .unwrap()
            .enabled
    );
}
