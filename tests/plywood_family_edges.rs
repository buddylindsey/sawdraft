use sawdraft::{application::Session, defaults, model::*, persistence};

fn family(variants: Vec<PlywoodVariant>) -> PlywoodFamily {
    PlywoodFamily {
        id: "custom-family".into(),
        name: "Unspecified custom sheet".into(),
        variants,
        appearance: None,
    }
}

#[test]
fn partial_catalogs_preserve_only_explicit_nominal_requirements() {
    let mut project = defaults::legacy_project();
    project.plywood_families = vec![family(vec![])];
    let parsed = persistence::parse_project(&serde_json::to_string(&project).unwrap()).unwrap();
    assert_eq!(parsed.plywood_families, project.plywood_families);
    // Two different nominal requirements may explicitly reference the same product.
    // Neither the physical thickness nor the free-form label defines these keys.
    project.plywood_families[0].variants = vec![
        PlywoodVariant {
            nominal_thickness: l("3/4"),
            material_id: "ply34".into(),
        },
        PlywoodVariant {
            nominal_thickness: l("23/32"),
            material_id: "ply34".into(),
        },
    ];
    let parsed = persistence::parse_project(&serde_json::to_string(&project).unwrap()).unwrap();
    assert_eq!(parsed.plywood_families, project.plywood_families);
    assert_eq!(parsed.materials, project.materials);
    assert_eq!(parsed.stocks, project.stocks);
}

#[test]
fn session_rejects_invalid_nominal_keys_and_family_identities_without_file_parsing() {
    let mut session = Session::new(defaults::legacy_project());
    let before = session.project().clone();
    for nominal in [l("0"), l("-1/4"), l("19.05 mm")] {
        let mut candidate = before.clone();
        candidate.plywood_families = vec![family(vec![
            PlywoodVariant {
                nominal_thickness: l("3/4"),
                material_id: "ply34".into(),
            },
            PlywoodVariant {
                nominal_thickness: nominal,
                material_id: "ply14".into(),
            },
        ])];
        assert!(session.apply(session.preview_project(candidate)).is_err());
        assert_eq!(session.project(), &before);
    }
    for id in ["", "  ", "ply34"] {
        let mut candidate = before.clone();
        let mut invalid = family(vec![]);
        invalid.id = id.into();
        candidate.plywood_families.push(invalid);
        assert!(session.apply(session.preview_project(candidate)).is_err());
        assert_eq!(session.project(), &before);
    }
}

fn portable_source() -> Project {
    let mut project = defaults::legacy_project();
    let mut run = Run::new("Source", RunKind::Wall);
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Portable cabinet"));
    project.rooms[0].runs = vec![run];
    project.plywood_families = vec![family(vec![PlywoodVariant {
        nominal_thickness: l("3/4"),
        material_id: "ply34".into(),
    }])];
    project
}

#[test]
fn family_color_edits_keep_fabrication_bases_and_handoff_current() {
    use sawdraft::project_work;

    let mut project = portable_source();
    project.plywood_families[0].appearance = Some(PlywoodAppearance {
        color: "#76543B".into(),
    });
    let mut session = Session::new(project);
    session.record_handoff().unwrap();
    let before = session.project().clone();
    let source_basis = project_work::source_basis(&before);
    let requirements_basis = project_work::requirements_basis(session.design());
    assert!(project_work::handoff_is_current(
        session.project(),
        session.design()
    ));

    let mut candidate = before.clone();
    candidate.plywood_families[0]
        .appearance
        .as_mut()
        .unwrap()
        .color = "#ABCDEF".into();
    let preview = session.preview_project(candidate);
    assert_eq!(session.project(), &before);
    session.apply(preview).unwrap();
    assert_eq!(
        session.project().plywood_families[0]
            .appearance
            .as_ref()
            .unwrap()
            .color,
        "#ABCDEF"
    );
    assert_eq!(project_work::source_basis(session.project()), source_basis);
    assert_eq!(
        project_work::requirements_basis(session.design()),
        requirements_basis
    );
    assert_eq!(session.project().workshop_handoff, before.workshop_handoff);
    assert!(project_work::handoff_is_current(
        session.project(),
        session.design()
    ));

    // Physical catalog mappings must remain in the fabrication source even while
    // this catalog is inactive: a future resolver will consume these mappings.
    let mut candidate = session.project().clone();
    candidate.plywood_families[0].variants[0].material_id = "ply14".into();
    session.apply(session.preview_project(candidate)).unwrap();
    assert_ne!(project_work::source_basis(session.project()), source_basis);
    assert!(!project_work::handoff_is_current(
        session.project(),
        session.design()
    ));
}

fn import_source(source: &Project, destination: Project) -> Session {
    persistence::validate_references(source).unwrap();
    persistence::validate_references(&destination).unwrap();
    let doc =
        persistence::cabinet_document(source, &source.rooms[0].runs[0].cabinets[0].id).unwrap();
    let mut session = Session::new(destination);
    let before = session.project().clone();
    let preview = session
        .preview_import(
            &serde_json::to_string(&doc).unwrap(),
            &before.rooms[0].id,
            &before.rooms[0].runs[0].id,
        )
        .expect("valid portable catalogs must remap global ID collisions");
    assert_eq!(session.project(), &before, "preview must not mutate");
    session.apply(preview).unwrap();
    persistence::validate_references(session.project()).unwrap();
    session
}

#[test]
fn import_remaps_family_colliding_with_existing_material_or_layout_identity() {
    let source = portable_source();
    for layout_collision in [false, true] {
        let mut destination = source.clone();
        destination.plywood_families.clear();
        if layout_collision {
            destination.rooms[0].id = "custom-family".into();
        } else {
            let mut material = destination.material("ply34").unwrap().clone();
            material.id = "custom-family".into();
            material.name = "Unrelated existing sheet".into();
            destination.materials.push(material);
        }
        let before = destination.clone();
        let session = import_source(&source, destination);
        let result = session.project();
        assert_eq!(result.materials, before.materials);
        assert_eq!(result.stocks, before.stocks);
        assert_eq!(result.rooms[0].id, before.rooms[0].id);
        assert_eq!(result.plywood_families.len(), 1);
        let imported = &result.plywood_families[0];
        assert_ne!(imported.id, "custom-family");
        let mut expected = source.plywood_families[0].clone();
        expected.id = imported.id.clone();
        assert_eq!(imported, &expected);
        assert_eq!(
            result.material(&imported.variants[0].material_id),
            source.material("ply34")
        );
    }
}

#[test]
fn import_remaps_material_colliding_with_existing_family_and_updates_variant() {
    let mut source = portable_source();
    let mut incoming_material = source.material("ply34").unwrap().clone();
    incoming_material.id = "custom-sheet".into();
    incoming_material.thickness = l("23/32");
    source.materials.push(incoming_material.clone());
    source.plywood_families[0].variants[0].material_id = incoming_material.id.clone();
    let mut destination = portable_source();
    destination.plywood_families[0].id = "custom-sheet".into();
    let before = destination.clone();
    let session = import_source(&source, destination);
    let result = session.project();
    for material in &before.materials {
        assert_eq!(result.material(&material.id), Some(material));
    }
    assert_eq!(result.stocks, before.stocks);
    assert_eq!(result.plywood_families.len(), 2);
    assert!(
        result
            .plywood_families
            .contains(&before.plywood_families[0])
    );
    let imported = result
        .plywood_families
        .iter()
        .find(|family| family.id == "custom-family")
        .unwrap();
    assert_eq!(imported.variants[0].nominal_thickness, l("3/4"));
    let material_id = &imported.variants[0].material_id;
    assert_ne!(material_id, "custom-sheet");
    incoming_material.id = material_id.clone();
    assert_eq!(result.material(material_id), Some(&incoming_material));
    assert_eq!(result.materials.len(), before.materials.len() + 1);
}

#[test]
fn adoption_remaps_incoming_catalog_ids_colliding_with_existing_families() {
    for conflicting_id in [
        "diy-ply34",
        "walnut34",
        sawdraft::construction::BLUM_F,
        "stock-diy-ply34",
    ] {
        let mut project = portable_source();
        project.plywood_families[0].id = conflicting_id.into();
        persistence::validate_references(&project).unwrap();
        let cabinet_id = project.rooms[0].runs[0].cabinets[0].id.clone();
        let mut session = Session::new(project);
        let before = session.project().clone();
        let candidate = sawdraft::construction::adopt(session.project(), &cabinet_id)
            .expect("adoption must remap catalog IDs against existing family identities");
        let preview = session.preview_project(candidate);
        assert_eq!(session.project(), &before);
        session.apply(preview).unwrap();
        let result = session.project();
        persistence::validate_references(result).unwrap();
        assert_eq!(result.plywood_families, before.plywood_families);
        for material in &before.materials {
            assert_eq!(result.material(&material.id), Some(material));
        }
        for stock in &before.stocks {
            assert!(result.stocks.contains(stock));
        }
        let cabinet = result.cabinet(&cabinet_id).unwrap().2;
        let profile = result.profile(cabinet).unwrap();
        assert_eq!(profile.recipe, ConstructionRecipe::Diy2026);
        let case = result.material(&profile.case_material).unwrap();
        assert_eq!(case.thickness, l("23/32"));
        assert_ne!(case.id, conflicting_id);
        assert!(result.stocks.iter().any(|s| s.material_id == case.id));
        assert_eq!(
            result.hardware_item(&cabinet.slide_id).unwrap().sku,
            "563F5330B"
        );
        assert!(
            result
                .hardwood_purchasing
                .contains_key(&profile.frame_material)
        );
        let adopted = result.clone();
        assert!(session.undo());
        assert_eq!(session.project().plywood_families, before.plywood_families);
        assert_eq!(session.project().materials, before.materials);
        assert!(session.redo());
        assert_eq!(session.project().materials, adopted.materials);
        assert_eq!(session.project().plywood_families, adopted.plywood_families);
    }
}
