#![cfg(feature = "gui")]
#[path = "support/type_plywood.rs"]
mod composite;
#[path = "support/finish_material_ui.rs"]
mod support;
use support::*;

#[test]
fn project_finish_change_preserves_coverage_and_trim_intent() {
    let mut p = configured();
    p.finish_panels.as_mut().unwrap().trim_allowance = l("3/16");
    let mut h = Harness::new(SIZES[0], p);
    materials(&mut h);
    choose(&mut h, "plywood.project.finish", "maple");
    click(&mut h, "plywood.apply");
    choose(&mut h, "plywood.project.finish", "birch");
    click(&mut h, "plywood.apply");
    let settings = h.app.session.project().finish_panels.as_ref().unwrap();
    assert!(!settings.enabled);
    assert_eq!(settings.trim_allowance, l("3/16"));
    assert_eq!(settings.material, PlywoodChoice::FamilyId("birch".into()));
}

#[test]
fn logical_finish_reset_clears_member_material_pin_but_preserves_face_intent_and_support() {
    let f = composite::fixture();
    let mut p = f.project;
    p.finish_panels = configured().finish_panels;
    let root = f.floor;
    let member = composite::modules(&p, &root)
        .into_iter()
        .find(|id| id != &root)
        .unwrap();
    for id in [&root, &member] {
        p.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
            material: Some(PlywoodChoice::FamilyId("maple".into())),
            faces: FinishPanelFaces {
                right: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            ..Default::default()
        });
    }
    let support = p.cabinet("support").unwrap().2.clone();
    let mut h = Harness::new(SIZES[1], p);
    h.click(&format!("drawing.{root}"));
    click(&mut h, "details.plywood.customize");
    click(&mut h, "details.plywood.finish.reset");
    click(&mut h, "details.plywood.apply");
    let p = h.app.session.project();
    for id in [&root, &member] {
        let c = p.cabinet(id).unwrap().2;
        assert_eq!(
            p.construction(c).unwrap().family_id(MaterialRole::Finish),
            Some("walnut")
        );
        assert_eq!(
            c.finish_panels.as_ref().unwrap().faces.right,
            FinishFaceMode::LeaveUncovered
        );
        assert!(c.finish_panels.as_ref().unwrap().material.is_none());
    }
    assert_eq!(p.cabinet("support").unwrap().2, &support);
}

#[test]
fn project_finish_repairs_do_not_depend_on_inheriting_cabinets() {
    for size in SIZES {
        for empty in [true, false] {
            let mut p = configured();
            p.plywood_families
                .iter_mut()
                .find(|f| f.id == "walnut")
                .unwrap()
                .variants
                .clear();
            if empty {
                p.rooms[0].runs[0].cabinets.clear();
            } else {
                for c in &mut p.rooms[0].runs[0].cabinets {
                    c.finish_panels = Some(CabinetFinishPanels {
                        material: Some(PlywoodChoice::FamilyId("maple".into())),
                        ..Default::default()
                    });
                }
            }
            let mut h = Harness::new(size, p);
            let before = h.app.session.project().clone();
            materials(&mut h);
            assert!(label(&mut h, "plywood.project.finish.effective").contains("walnut"));
            click(&mut h, "plywood.repair.variant.walnut.finish");
            assert!(h.app.widget_rects.contains_key("catalog.variant.0.nominal"));
            assert_eq!(h.app.session.project(), &before);
        }
    }
}

#[test]
fn absent_builtin_finish_repair_reveals_existing_family_choice() {
    for size in SIZES {
        let mut p = fixture();
        p.materials.retain(|m| m.id != "walnut-ply14");
        p.stocks.retain(|s| s.material_id != "walnut-ply14");
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        materials(&mut h);
        click(&mut h, "plywood.repair.choose.finish");
        choose(&mut h, "plywood.project.finish", "walnut");
        assert_eq!(h.app.session.project(), &before);
        click(&mut h, "plywood.apply");
        assert_eq!(
            h.app.session.project().finish_material().material_id(),
            "walnut-14"
        );
    }
}
