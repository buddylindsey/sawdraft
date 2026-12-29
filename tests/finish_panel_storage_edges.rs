use sawdraft::{application::Session, defaults, measure::Length, model::*, persistence};
use serde_json::json;

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Storage edges", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Base, "Cabinet");
    c.id = "a".into();
    run.cabinets.push(c);
    p.rooms[0].runs.push(run);
    p
}

#[test]
fn project_only_intent_is_captured_and_reexport_retains_local_source_context() {
    let mut p = fixture();
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: Length::mm(3, 1),
    });
    let source = Session::new(p);
    let before = source.project().clone();
    let doc = persistence::cabinet_document(&before, "a").unwrap();
    let local = doc.cabinet.finish_panels.as_ref().unwrap();
    assert_eq!(local.enabled, Some(true));
    assert_eq!(local.trim_allowance, Some(Length::mm(3, 1)));
    assert_eq!(
        local.material,
        Some(PlywoodChoice::MaterialId("ply14".into()))
    );
    assert_eq!(local.faces, FinishPanelFaces::default());
    assert_eq!(local.base_faces, FinishBaseFaces::default());
    assert_eq!(source.project(), &before);
    assert!(
        source
            .project()
            .cabinet("a")
            .unwrap()
            .2
            .finish_panels
            .is_none()
    );

    let mut target = fixture();
    target.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("ply34".into()),
        trim_allowance: Length::ZERO,
    });
    let mut target = Session::new(target);
    let room = target.project().rooms[0].id.clone();
    let run = target.project().rooms[0].runs[0].id.clone();
    let preview = target
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room, &run)
        .unwrap();
    let id = preview.project().rooms[0].runs[0]
        .cabinets
        .last()
        .unwrap()
        .id
        .clone();
    target.apply(preview).unwrap();
    let reexport = persistence::cabinet_document(target.project(), &id).unwrap();
    assert_eq!(reexport.cabinet.finish_panels, doc.cabinet.finish_panels);
}

#[test]
fn absent_project_intent_stays_disabled_through_enabled_destination_and_reexport() {
    for local in [
        None,
        Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            base_faces: FinishBaseFaces {
                front: FinishFaceMode::Cover,
                ..Default::default()
            },
            ..Default::default()
        }),
        Some(CabinetFinishPanels {
            enabled: Some(true),
            ..Default::default()
        }),
    ] {
        let mut p = fixture();
        p.cabinet_mut("a").unwrap().finish_panels = local.clone();
        let source = Session::new(p);
        let before = source.project().clone();
        let doc = persistence::cabinet_document(&before, "a").unwrap();
        let mut expected = local.unwrap_or_default();
        expected.enabled.get_or_insert(false);
        assert_eq!(doc.cabinet.finish_panels, Some(expected));
        assert_eq!(source.project(), &before);

        let mut target = fixture();
        target.finish_panels = Some(FinishPanelSettings {
            enabled: true,
            material: PlywoodChoice::MaterialId("ply34".into()),
            trim_allowance: Length::inch(1, 8),
        });
        // This unrelated existing cabinet starts at the wall boundary. Preserve
        // the storage test's uncovered base ends when enabling the destination.
        target.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
            base_faces: FinishBaseFaces {
                left: FinishFaceMode::LeaveUncovered,
                right: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            ..Default::default()
        });
        let mut target = Session::new(target);
        let settings = target.project().finish_panels.clone();
        let unrelated = target.project().cabinet("a").unwrap().2.clone();
        let room = target.project().rooms[0].id.clone();
        let run = target.project().rooms[0].runs[0].id.clone();
        let preview = target
            .preview_import(&serde_json::to_string(&doc).unwrap(), &room, &run)
            .unwrap();
        let id = preview.project().rooms[0].runs[0]
            .cabinets
            .last()
            .unwrap()
            .id
            .clone();
        target.apply(preview).unwrap();
        assert_eq!(target.project().finish_panels, settings);
        assert_eq!(target.project().cabinet("a").unwrap().2, &unrelated);
        assert_eq!(
            target.project().cabinet(&id).unwrap().2.finish_panels,
            doc.cabinet.finish_panels
        );
        let reexport = persistence::cabinet_document(target.project(), &id).unwrap();
        let finish = reexport.cabinet.finish_panels.as_ref().unwrap();
        let original = doc.cabinet.finish_panels.as_ref().unwrap();
        assert_eq!(finish.enabled, original.enabled);
        assert_eq!(finish.faces, original.faces);
        assert_eq!(finish.base_faces, original.base_faces);
    }
}

#[test]
fn typed_invalid_trim_or_material_cannot_be_applied_and_zero_trim_is_valid() {
    let mut s = Session::new(fixture());
    let before = s.project().clone();
    for (material, trim) in [
        ("ply14", Length::inch(-1, 8)),
        ("poplar", Length::ZERO),
        ("missing", Length::ZERO),
    ] {
        let mut next = before.clone();
        next.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
            material: Some(PlywoodChoice::MaterialId(material.into())),
            trim_allowance: Some(trim),
            ..Default::default()
        });
        let preview = s.preview_project(next);
        assert!(s.validate_change(&preview).is_err());
        assert!(s.apply(preview).is_err());
        assert_eq!(s.project(), &before);
    }
    let mut next = before.clone();
    next.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
        material: Some(PlywoodChoice::MaterialId("ply14".into())),
        trim_allowance: Some(Length::ZERO),
        ..Default::default()
    });
    assert!(s.validate_change(&s.preview_project(next)).is_ok());
}

#[test]
fn frozen_versions_reject_new_fields_and_absence_stays_absent() {
    let p = fixture();
    let mut project = serde_json::to_value(&p).unwrap();
    assert!(project.get("finish_panels").is_none());
    assert!(
        project["rooms"][0]["runs"][0]["cabinets"][0]
            .get("finish_panels")
            .is_none()
    );
    let mut doc = serde_json::to_value(persistence::cabinet_document(&p, "a").unwrap()).unwrap();
    assert_eq!(doc["cabinet"]["finish_panels"]["enabled"], json!(false));
    project["format_version"] = json!(23);
    project["finish_panels"] = json!({
        "enabled":false, "material":{"material_id":"ply14"}, "trim_allowance":"0"
    });
    assert!(persistence::parse_project(&project.to_string()).is_err());
    doc["format_version"] = json!(13);
    doc["cabinet"]["finish_panels"] = json!({});
    assert!(persistence::parse_cabinet(&doc.to_string()).is_err());
}

#[path = "support/type_plywood.rs"]
mod grouped_support;

#[test]
fn grouped_member_export_resolves_owner_settings_without_replacing_physical_face_intent() {
    let f = grouped_support::fixture();
    for root in [&f.floor, &f.stack] {
        let member = f.project.rooms[0].runs[0]
            .cabinets
            .iter()
            .find(|c| {
                c.id != *root && f.project.construction(c).unwrap().owner().root().id == *root
            })
            .unwrap()
            .id
            .clone();
        let face_intent = CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            base_faces: FinishBaseFaces {
                front: FinishFaceMode::LeaveUncovered,
                back: FinishFaceMode::Cover,
                ..Default::default()
            },
            ..Default::default()
        };
        let explicit = CabinetFinishPanels {
            material: Some(PlywoodChoice::FamilyId("maple".into())),
            enabled: Some(true),
            trim_allowance: Some(Length::ZERO),
            ..face_intent.clone()
        };
        for local in [None, Some(face_intent), Some(explicit)] {
            let mut p = f.project.clone();
            p.finish_panels = Some(FinishPanelSettings {
                enabled: true,
                material: PlywoodChoice::FamilyId("birch".into()),
                trim_allowance: Length::inch(1, 8),
            });
            p.cabinet_mut(root).unwrap().finish_panels = Some(CabinetFinishPanels {
                material: Some(PlywoodChoice::FamilyId("walnut".into())),
                enabled: Some(false),
                trim_allowance: Some(Length::mm(3, 1)),
                // The root's physical faces do not belong to the exported member.
                faces: FinishPanelFaces {
                    back: FinishFaceMode::Cover,
                    ..Default::default()
                },
                base_faces: FinishBaseFaces {
                    left: FinishFaceMode::Cover,
                    ..Default::default()
                },
            });
            p.cabinet_mut(&member).unwrap().finish_panels = local.clone();
            let source = Session::new(p);
            let before = source.project().clone();
            let doc = persistence::cabinet_document(source.project(), &member).unwrap();
            let mut expected = local.unwrap_or_default();
            expected
                .material
                .get_or_insert(PlywoodChoice::FamilyId("walnut".into()));
            expected.enabled.get_or_insert(false);
            expected.trim_allowance.get_or_insert(Length::mm(3, 1));
            assert_eq!(doc.cabinet.finish_panels, Some(expected.clone()));
            assert_eq!(source.project(), &before);

            let selected = match expected.material.as_ref().unwrap() {
                PlywoodChoice::FamilyId(id) => id.clone(),
                _ => unreachable!(),
            };
            let mut target = fixture();
            // Force both catalog identities to remap while keeping their physical product.
            let family = before
                .plywood_families
                .iter()
                .find(|f| f.id == selected)
                .unwrap()
                .clone();
            let source_sheet = before.material(&format!("{selected}-14")).unwrap().clone();
            let mut conflicting_sheet = source_sheet.clone();
            conflicting_sheet.name = "Different destination product".into();
            conflicting_sheet.thickness = Length::inch(7, 32);
            target.materials.push(conflicting_sheet);
            let mut conflicting_family = family;
            conflicting_family.name = "Different destination family".into();
            conflicting_family
                .variants
                .retain(|v| v.material_id == source_sheet.id);
            target.plywood_families.push(conflicting_family);
            assert!(target.finish_panels.is_none());
            let import_run = Run::new("Imports", RunKind::Wall);
            let run = import_run.id.clone();
            target.rooms[0].runs.push(import_run);
            let mut destination = Session::new(target);
            let target_before = destination.project().clone();
            let room = target_before.rooms[0].id.clone();
            let preview = destination
                .preview_import(&serde_json::to_string(&doc).unwrap(), &room, &run)
                .unwrap();
            let imported_id = preview.project().rooms[0].runs[1]
                .cabinets
                .last()
                .unwrap()
                .id
                .clone();
            destination.apply(preview).unwrap();
            assert_eq!(
                destination.project().finish_panels,
                target_before.finish_panels
            );
            assert_eq!(
                destination.project().cabinet("a").unwrap().2,
                target_before.cabinet("a").unwrap().2
            );
            let imported = destination.project().cabinet(&imported_id).unwrap().2;
            let finish = imported.finish_panels.as_ref().unwrap();
            assert_eq!(finish.faces, expected.faces);
            assert_eq!(finish.base_faces, expected.base_faces);
            assert_eq!(finish.enabled, expected.enabled);
            assert_eq!(finish.trim_allowance, expected.trim_allowance);
            let Some(PlywoodChoice::FamilyId(remapped)) = &finish.material else {
                panic!("missing imported family");
            };
            assert_ne!(remapped, &selected);
            let imported_family = destination
                .project()
                .plywood_families
                .iter()
                .find(|f| &f.id == remapped)
                .unwrap();
            let variant = imported_family
                .variants
                .iter()
                .find(|v| v.nominal_thickness == Length::inch(1, 4))
                .unwrap();
            assert_ne!(variant.material_id, source_sheet.id);
            let mut imported_sheet = destination
                .project()
                .material(&variant.material_id)
                .unwrap()
                .clone();
            imported_sheet.id = source_sheet.id.clone();
            assert_eq!(imported_sheet, source_sheet);
            let reexport =
                persistence::cabinet_document(destination.project(), &imported_id).unwrap();
            assert_eq!(reexport.cabinet.finish_panels, imported.finish_panels);
        }
    }
}
