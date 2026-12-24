use sawdraft::{application::Session, construction::MaterialRole, defaults, model::*, persistence};
use serde_json::json;

fn fixture() -> Project {
    let mut p = defaults::empty_project();
    let mut run = Run::new("Wall", RunKind::Wall);
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Base");
    cabinet.id = "base".into();
    run.cabinets.push(cabinet);
    p.rooms[0].runs.push(run);
    p.plywood_families.push(PlywoodFamily {
        id: "selected".into(),
        name: "Selected sheets".into(),
        appearance: None,
        variants: [("3/4", "diy-ply34"), ("1/2", "diy-ply12"), ("1/4", "ply14")]
            .into_iter()
            .map(|(nominal, id)| PlywoodVariant {
                nominal_thickness: l(nominal),
                material_id: id.into(),
            })
            .collect(),
    });
    p
}

#[test]
fn diy_recipe_uses_its_own_nominal_requirements_and_partial_export_captures_fallbacks() {
    let mut s = Session::new(fixture());
    let mut candidate = s.project().clone();
    candidate.plywood_defaults = Some(PlywoodDefaults {
        general: Some("selected".into()),
        ..Default::default()
    });
    s.apply(s.preview_project(candidate)).unwrap();
    let c = s
        .project()
        .construction(s.project().cabinet("base").unwrap().2)
        .unwrap();
    for (role, id) in [
        (MaterialRole::Drawer, "diy-ply34"),
        (MaterialRole::DrawerBottom, "diy-ply12"),
        (MaterialRole::DrawerPanel, "ply14"),
    ] {
        assert_eq!(c.material(role).unwrap().id, id);
    }
    let mut candidate = s.project().clone();
    candidate.plywood_defaults = Some(PlywoodDefaults {
        general: None,
        roles: [(MaterialRole::Back, "selected".into())].into(),
    });
    s.apply(s.preview_project(candidate)).unwrap();
    let doc = persistence::cabinet_document(s.project(), "base").unwrap();
    assert_eq!(
        doc.cabinet.plywood_context[&MaterialRole::Case],
        PlywoodChoice::MaterialId("diy-ply34".into())
    );
    assert_eq!(
        doc.cabinet.plywood_context[&MaterialRole::Back],
        PlywoodChoice::FamilyId("selected".into())
    );
    assert!(
        s.project()
            .cabinet("base")
            .unwrap()
            .2
            .plywood_context
            .is_empty()
    );
}

#[test]
fn frozen_versions_reject_selection_fields_and_current_versions_validate_role_references() {
    let mut p = fixture();
    // These fixtures predate physical-material appearance (project v23).
    for material in &mut p.materials {
        material.appearance = None;
    }
    let mut value = serde_json::to_value(&p).unwrap();
    value["format_version"] = json!(19);
    let migrated = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(migrated.rooms, p.rooms);
    assert!(migrated.plywood_defaults.is_none());
    value["plywood_defaults"] = json!({"general":"selected"});
    assert!(persistence::parse_project(&value.to_string()).is_err());
    value["format_version"] = json!(20);
    assert!(persistence::parse_project(&value.to_string()).is_ok());
    for choice in [
        json!({"roles":{"frame":"selected"}}),
        json!({"general":"missing"}),
        json!({"roles":{"unknown":"selected"}}),
    ] {
        value["plywood_defaults"] = choice;
        assert!(persistence::parse_project(&value.to_string()).is_err());
    }
    let mut doc = serde_json::to_value(persistence::cabinet_document(&p, "base").unwrap()).unwrap();
    doc["cabinet"]["plywood_context"] = json!({"case":{"family_id":"selected"}});
    assert!(persistence::parse_cabinet(&doc.to_string()).is_ok());
    doc["format_version"] = json!(10);
    assert!(persistence::parse_cabinet(&doc.to_string()).is_err());
}

#[test]
fn templates_without_selections_keep_embedded_fallbacks_under_destination_defaults() {
    let source = fixture();
    let document = persistence::cabinet_document(&source, "base").unwrap();
    assert!(document.cabinet.plywood_context.is_empty());
    let mut s = Session::new(fixture());
    let room = s.project().rooms[0].id.clone();
    let run = s.project().rooms[0].runs[0].id.clone();
    s.apply(
        s.preview_import(&serde_json::to_string(&document).unwrap(), &room, &run)
            .unwrap(),
    )
    .unwrap();
    let imported = s.project().rooms[0].runs[0]
        .cabinets
        .last()
        .unwrap()
        .id
        .clone();
    let mut candidate = s.project().clone();
    candidate.plywood_families[0].variants.clear();
    candidate.plywood_defaults = Some(PlywoodDefaults {
        general: Some("selected".into()),
        ..Default::default()
    });
    s.apply(s.preview_project(candidate)).unwrap();
    let c = s
        .project()
        .construction(s.project().cabinet(&imported).unwrap().2)
        .unwrap();
    assert_eq!(c.material(MaterialRole::Case).unwrap().id, "diy-ply34");
    assert_eq!(
        c.material(MaterialRole::DrawerPanel).unwrap().id,
        "walnut-ply14"
    );
    assert!(
        s.project()
            .construction(s.project().cabinet("base").unwrap().2)
            .unwrap()
            .material(MaterialRole::Case)
            .is_none()
    );
    assert!(source.plywood_defaults.is_none());
}

fn legacy_fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Wall", RunKind::Wall);
    let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Upper");
    cabinet.id = "upper".into();
    cabinet.width = l("30");
    run.cabinets.push(cabinet);
    p.rooms[0].runs = vec![run];
    let mut variants = vec![];
    for (nominal, actual, id) in [
        ("3/4", "23/32", "selected34"),
        ("1/4", "7/32", "selected14"),
    ] {
        let mut material = p.material("ply34").unwrap().clone();
        material.id = id.into();
        material.nominal = "Not a requirement key".into();
        material.thickness = l(actual);
        p.materials.push(material);
        variants.push(PlywoodVariant {
            nominal_thickness: l(nominal),
            material_id: id.into(),
        });
    }
    p.plywood_families.push(PlywoodFamily {
        id: "selected".into(),
        name: "Selected".into(),
        appearance: None,
        variants,
    });
    p
}

#[test]
fn customized_legacy_back_and_case_keep_assignment_nominals_through_session() {
    let mut p = legacy_fixture();
    let mut profile = p.profiles[0].clone();
    profile.back_material = "ply34".into();
    profile.case_material = "ply14".into();
    p.cabinet_mut("upper").unwrap().profile_override = Some(profile.clone());
    let mut s = Session::new(p);
    let mut candidate = s.project().clone();
    candidate.plywood_defaults = Some(PlywoodDefaults {
        general: Some("selected".into()),
        ..Default::default()
    });
    s.apply(s.preview_project(candidate)).unwrap();
    let cabinet = s.project().cabinet("upper").unwrap().2;
    assert_eq!(cabinet.profile_override.as_ref(), Some(&profile));
    assert_eq!(cabinet.width, l("30"));
    let view = s.project().construction(cabinet).unwrap();
    assert_eq!(view.material(MaterialRole::Back).unwrap().id, "selected34");
    assert_eq!(view.material(MaterialRole::Case).unwrap().id, "selected14");
    for (role, id, thickness) in [
        ("case-back", "selected34", "23/32"),
        ("case-bottom", "selected14", "7/32"),
    ] {
        let part = s.design().parts.iter().find(|p| p.role == role).unwrap();
        assert_eq!(part.material_id, id);
        assert_eq!(part.thickness, l(thickness));
    }
    let bottom = s
        .design()
        .parts
        .iter()
        .find(|p| p.role == "case-bottom")
        .unwrap();
    assert_eq!(bottom.width, l("29 9/16"));
}

#[test]
fn unknown_legacy_nominal_preserves_fallback_but_selected_family_is_unresolved() {
    for nominal in ["supplier grade", "approximately 3/4 in", "0 in", "-1/4 in"] {
        let mut p = legacy_fixture();
        let material = p.materials.iter_mut().find(|m| m.id == "ply34").unwrap();
        material.nominal = nominal.into();
        // Neither this suggestive name nor the exact actual thickness supplies the key.
        material.name = "3/4 inch plywood".into();
        let mut s = Session::new(p);
        let view = s
            .project()
            .construction(s.project().cabinet("upper").unwrap().2)
            .unwrap();
        assert_eq!(view.nominal_thickness(MaterialRole::Case), None);
        assert_eq!(
            view.material(MaterialRole::Case).unwrap().thickness,
            l("3/4")
        );
        let mut candidate = s.project().clone();
        candidate.plywood_defaults = Some(PlywoodDefaults {
            general: None,
            roles: [(MaterialRole::Case, "selected".into())].into(),
        });
        s.apply(s.preview_project(candidate)).unwrap();
        let view = s
            .project()
            .construction(s.project().cabinet("upper").unwrap().2)
            .unwrap();
        assert!(view.material(MaterialRole::Case).is_none());
        assert_eq!(s.project().cabinet("upper").unwrap().2.width, l("30"));
        let part = s
            .design()
            .parts
            .iter()
            .find(|p| p.role == "case-bottom")
            .unwrap();
        assert_eq!(part.thickness, l("0"));
        assert!(!part.ready);
        let doc = persistence::cabinet_document(s.project(), "upper").unwrap();
        assert_eq!(
            doc.cabinet.plywood_context[&MaterialRole::Case],
            PlywoodChoice::FamilyId("selected".into())
        );
    }
}

#[test]
fn unknown_legacy_drawer_bottom_nominal_remains_planning_only() {
    let mut p = legacy_fixture();
    let mut base = Cabinet::preset(CabinetKind::Base, "Base");
    base.id = "base".into();
    p.rooms[0].runs[0].cabinets = vec![base];
    p.materials
        .iter_mut()
        .find(|m| m.id == "ply14")
        .unwrap()
        .nominal = "Unknown".into();
    let mut s = Session::new(p);
    let mut candidate = s.project().clone();
    candidate.plywood_defaults = Some(PlywoodDefaults {
        general: None,
        roles: [(MaterialRole::DrawerBottom, "selected".into())].into(),
    });
    s.apply(s.preview_project(candidate)).unwrap();
    let view = s
        .project()
        .construction(s.project().cabinet("base").unwrap().2)
        .unwrap();
    assert!(view.material(MaterialRole::DrawerBottom).is_none());
    let bottoms: Vec<_> = s
        .design()
        .parts
        .iter()
        .filter(|p| p.role == "drawer-bottom")
        .collect();
    assert!(!bottoms.is_empty());
    assert!(bottoms.iter().all(|p| !p.ready && p.thickness == l("0")));
}

fn unavailable(p: &mut Project, role: MaterialRole) {
    p.plywood_families.push(PlywoodFamily {
        id: "unavailable".into(),
        name: "Awaiting measurements".into(),
        appearance: None,
        variants: vec![],
    });
    p.plywood_defaults = Some(PlywoodDefaults {
        general: None,
        roles: [(role, "unavailable".into())].into(),
    });
}

#[test]
fn measured_sink_fit_becomes_provisional_when_case_or_back_variant_is_unresolved() {
    for role in [MaterialRole::Case, MaterialRole::Back] {
        let mut p = legacy_fixture();
        p.materials
            .iter_mut()
            .find(|m| m.id == "ply34")
            .unwrap()
            .thickness = l("23/32");
        p.materials
            .iter_mut()
            .find(|m| m.id == "ply14")
            .unwrap()
            .thickness = l("7/32");
        let mut c = Cabinet::preset(CabinetKind::Sink, "Sink");
        c.id = "sink-base".into();
        c.width = l("36");
        c.sections[0].fronts = vec![Front::new(FrontKind::FalseFront)];
        let mut sink = defaults::example_sink(l("12"), l("8"));
        sink.mount = SinkMount::DropIn;
        sink.minimum_cabinet = Some(l("36"));
        sink.bowl_width = Some(l("12"));
        sink.bowl_front_back = Some(l("8"));
        sink.bowl_depth = Some(l("8"));
        sink.clearance = l("0");
        sink.center_x = if role == MaterialRole::Case {
            l("6 47/64")
        } else {
            l("18")
        };
        // Legacy back setback 3/4 + actual 7/32 = 31/32; nominal boundary is 1.
        sink.center_y = if role == MaterialRole::Back {
            l("4 63/64")
        } else {
            l("12")
        };
        sink.support = None;
        sink.apron = None;
        c.sinks = vec![sink];
        p.rooms[0].runs[0].cabinets = vec![c];
        let mut s = Session::new(p);
        assert!(!s.design().issues.iter().any(|i| i.field == "sink.position"));
        let mut candidate = s.project().clone();
        unavailable(&mut candidate, role);
        s.apply(s.preview_project(candidate)).unwrap();
        assert!(
            s.design()
                .issues
                .iter()
                .any(|i| i.field == "sink.position" && i.severity == Severity::Provisional)
        );
        assert!(
            s.design()
                .parts
                .iter()
                .filter(|p| p.cabinet_id == "sink-base")
                .all(|p| !p.ready)
        );
        // An independently known outer-boundary violation must still reject atomically.
        let before = s.project().clone();
        let mut invalid = before.clone();
        let sink = &mut invalid.cabinet_mut("sink-base").unwrap().sinks[0];
        if role == MaterialRole::Case {
            sink.center_x = l("5");
        } else {
            sink.center_y = l("3");
        }
        assert!(s.apply(s.preview_project(invalid)).is_err());
        assert_eq!(s.project(), &before);
    }
}

#[test]
fn unresolved_applied_panels_use_shared_known_geometry_and_do_not_reject_exact_fit() {
    use sawdraft::placement;
    let mut p = legacy_fixture();
    p.materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = l("23/32");
    let run = &mut p.rooms[0].runs[0];
    run.filler_left = l("0");
    run.fitting_allowance = l("0");
    let c = &mut run.cabinets[0];
    c.offset = l("23/32");
    c.surfaces.left = Surface::PlainPanel;
    c.surfaces.right = Surface::PlainPanel;
    c.surfaces.back = Surface::PlainPanel;
    let mut s = Session::new(p);
    for thickness in [l("23/32"), l("0")] {
        let p = s.project();
        let run = &p.rooms[0].runs[0];
        let c = &run.cabinets[0];
        for surface in [c.surfaces.left, c.surfaces.right, c.surfaces.back] {
            assert_eq!(placement::panel_thickness(p, c, surface), thickness);
        }
        let envelope = placement::envelope(p, run, c);
        assert_eq!(envelope.x, c.offset - thickness);
        assert_eq!(envelope.width, c.width + thickness * 2);
        assert_eq!(placement::island_rear_plane(p, run), l("0")); // Upper doesn't set rear datum.
        let panels: Vec<_> = s
            .design()
            .parts
            .iter()
            .filter(|p| p.role == "applied-panel")
            .collect();
        assert_eq!(panels.len(), 3);
        assert!(panels.iter().all(|p| p.thickness == thickness));
        let left = panels.iter().find(|p| p.name.contains("left")).unwrap();
        let back = panels.iter().find(|p| p.name.contains("back")).unwrap();
        assert_eq!(left.origin[0], -thickness);
        assert_eq!(back.origin[1], -thickness);
        let frame = p
            .construction(c)
            .unwrap()
            .material(MaterialRole::Frame)
            .unwrap()
            .thickness;
        assert_eq!(envelope.depth, c.depth + frame + thickness);
        assert!(
            !s.design()
                .issues
                .iter()
                .any(|i| i.field == "fit" && i.severity == Severity::Error)
        );
        if thickness != l("0") {
            let mut candidate = s.project().clone();
            unavailable(&mut candidate, MaterialRole::Case);
            s.apply(s.preview_project(candidate)).unwrap();
        }
    }
    assert!(s.design().parts.iter().all(|p| !p.ready));
    let mut invalid = s.project().clone();
    invalid.cabinet_mut("upper").unwrap().offset = l("-1");
    assert!(s.apply(s.preview_project(invalid)).is_err());
}

fn base_fixture(kind: CabinetKind) -> Project {
    let mut p = legacy_fixture();
    p.materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = l("23/32");
    let mut c = Cabinet::preset(kind, "Base");
    c.id = "base".into();
    c.width = l("36");
    c.sections[0].fronts = vec![Front::new(FrontKind::FalseFront)];
    p.rooms[0].runs[0].cabinets = vec![c];
    p
}

#[test]
fn plinth_fit_uses_physical_evidence_and_placeholder_lengths_stay_provisional() {
    let mut p = base_fixture(CabinetKind::Base);
    p.rooms[0].runs[0].platform.setback = l("24") - l("1 15/32");
    let mut s = Session::new(p);
    let cross = |s: &Session| {
        s.design()
            .parts
            .iter()
            .find(|p| p.name == "independent kick plate cross support")
            .unwrap()
            .finished_length
    };
    assert_eq!(cross(&s), l("1/32"));
    let mut missing = s.project().clone();
    unavailable(&mut missing, MaterialRole::Case);
    s.apply(s.preview_project(missing)).unwrap();
    assert_eq!(cross(&s), l("1/32")); // Illustrative fallback remains actual 23/32.
    let mut known_too_thick = s.project().clone();
    known_too_thick
        .materials
        .iter_mut()
        .find(|m| m.id == "selected34")
        .unwrap()
        .thickness = l("3/4");
    known_too_thick
        .plywood_defaults
        .as_mut()
        .unwrap()
        .roles
        .insert(MaterialRole::Case, "selected".into());
    assert!(s.apply(s.preview_project(known_too_thick)).is_err());
    let mut tighter = s.project().clone();
    tighter.rooms[0].runs[0].platform.setback = l("23");
    s.apply(s.preview_project(tighter)).unwrap();
    assert!(cross(&s) < l("0"));
    assert!(
        s.design()
            .issues
            .iter()
            .any(|i| i.field == "platform.setback" && i.severity == Severity::Provisional)
    );
    assert!(
        s.design()
            .parts
            .iter()
            .filter(|p| p.role == "platform")
            .all(|p| !p.ready && p.machining.is_empty())
    );
    for known_invalid in [false, true] {
        let mut invalid = s.project().clone();
        if known_invalid {
            invalid.plywood_defaults = None;
        } else {
            invalid.rooms[0].runs[0].platform.setback = l("24");
        }
        assert!(s.apply(s.preview_project(invalid)).is_err());
    }
    let mut invalid_height = s.project().clone();
    invalid_height.rooms[0].runs[0].platform.height = l("0");
    assert!(s.apply(s.preview_project(invalid_height)).is_err());
}

#[test]
fn right_sink_boundary_and_generated_collisions_require_resolved_geometry() {
    let mut p = base_fixture(CabinetKind::Sink);
    let mut sink = defaults::example_sink(l("12"), l("8"));
    sink.mount = SinkMount::DropIn;
    sink.minimum_cabinet = Some(l("36"));
    sink.bowl_width = Some(l("12"));
    sink.bowl_front_back = Some(l("8"));
    sink.bowl_depth = Some(l("8"));
    sink.clearance = l("0");
    sink.center_x = l("29 17/64");
    sink.center_y = l("12");
    sink.support = None;
    sink.apron = None;
    p.cabinet_mut("base").unwrap().sinks = vec![sink];
    let mut s = Session::new(p);
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error)
    );
    let mut missing = s.project().clone();
    unavailable(&mut missing, MaterialRole::Case);
    s.apply(s.preview_project(missing)).unwrap();
    // Move into the illustrative side. It is not evidence of the selected stock.
    let mut collision = s.project().clone();
    collision.cabinet_mut("base").unwrap().sinks[0].center_x = l("29 1/2");
    s.apply(s.preview_project(collision)).unwrap();
    assert!(
        s.design()
            .issues
            .iter()
            .any(|i| i.field == "sink.interference" && i.severity == Severity::Provisional)
    );
    assert!(
        s.design()
            .parts
            .iter()
            .all(|p| !p.ready && p.machining.is_empty())
    );
    let mut resolved = s.project().clone();
    resolved.plywood_defaults = None;
    assert!(s.apply(s.preview_project(resolved)).is_err());
    let mut overlap = s.project().clone();
    let mut second = overlap.cabinet("base").unwrap().2.sinks[0].clone();
    second.id = "second-sink".into();
    overlap.cabinet_mut("base").unwrap().sinks.push(second);
    assert!(s.apply(s.preview_project(overlap)).is_err());
}

#[test]
fn exported_base_platform_keeps_owner_context_and_independent_settings() {
    for unresolved in [false, true] {
        let mut source = Session::new(base_fixture(CabinetKind::Base));
        let mut candidate = source.project().clone();
        if unresolved {
            unavailable(&mut candidate, MaterialRole::Case);
        } else {
            candidate.plywood_defaults = Some(PlywoodDefaults {
                general: None,
                roles: [(MaterialRole::Case, "selected".into())].into(),
            });
        }
        source.apply(source.preview_project(candidate)).unwrap();
        let document = persistence::cabinet_document(source.project(), "base").unwrap();
        assert!(
            source
                .project()
                .cabinet("base")
                .unwrap()
                .2
                .plywood_context
                .is_empty()
        );
        let mut destination = base_fixture(CabinetKind::Base);
        sawdraft::layout::materialize_platforms(&mut destination);
        let room = destination.rooms[0].id.clone();
        let run = destination.rooms[0].runs[0].id.clone();
        let mut s = Session::new(destination);
        s.apply(
            s.preview_import(&serde_json::to_string(&document).unwrap(), &room, &run)
                .unwrap(),
        )
        .unwrap();
        let imported = s.project().rooms[0].runs[0]
            .cabinets
            .last()
            .unwrap()
            .id
            .clone();
        let mut independent = s.project().clone();
        let span = independent.rooms[0].runs[0]
            .platform_spans
            .as_mut()
            .unwrap()
            .iter_mut()
            .find(|span| span.members.contains(&imported))
            .unwrap();
        span.platform.height = l("5");
        span.platform.setback = l("3");
        let mut profile = independent.profiles[0].clone();
        profile.edge_allowance = l("1/8");
        span.profile_override = Some(profile);
        s.apply(s.preview_project(independent)).unwrap();
        let parts = |s: &Session| {
            s.design()
                .parts
                .iter()
                .filter(|p| p.cabinet_id == imported && p.role == "platform")
                .cloned()
                .collect::<Vec<_>>()
        };
        let before = parts(&s);
        assert!(!before.is_empty());
        let case_id = s
            .project()
            .construction(s.project().cabinet(&imported).unwrap().2)
            .unwrap()
            .material_id(MaterialRole::Case)
            .to_owned();
        assert!(before.iter().all(|p| p.material_id == case_id
            && p.finished_width == l("5")
            && p.width == l("5 1/4")));
        assert_eq!(
            before
                .iter()
                .find(|p| p.name.contains("cross"))
                .unwrap()
                .finished_length,
            l("19 9/16")
        );
        if unresolved {
            assert!(before.iter().all(|p| !p.ready && p.thickness == l("0")));
        }
        let mut changed = s.project().clone();
        changed.plywood_families.push(PlywoodFamily {
            id: "destination-only".into(),
            name: "Destination only".into(),
            appearance: None,
            variants: vec![],
        });
        changed.plywood_defaults = Some(PlywoodDefaults {
            general: Some("destination-only".into()),
            ..Default::default()
        });
        s.apply(s.preview_project(changed)).unwrap();
        assert_eq!(parts(&s), before);
    }
}

#[test]
fn interior_collision_dependencies_do_not_hide_independent_invalid_dimensions() {
    for role in [
        MaterialRole::Case,
        MaterialRole::Back,
        MaterialRole::DoorPanel,
    ] {
        let mut s = Session::new(base_fixture(CabinetKind::Base));
        let mut candidate = s.project().clone();
        unavailable(&mut candidate, role);
        candidate.cabinet_mut("base").unwrap().sections[0].shelves = ["one", "two"]
            .into_iter()
            .map(|id| Shelf {
                id: id.into(),
                kind: ShelfKind::Fixed,
                elevation: l("5"),
                depth: l("20"),
            })
            .collect();
        let preview = s.preview_project(candidate);
        if role == MaterialRole::DoorPanel {
            // Missing front infill has no bearing on these physical shelves.
            assert!(s.apply(preview).is_err());
            continue;
        }
        s.apply(preview).unwrap();
        assert!(
            s.design()
                .issues
                .iter()
                .any(|i| i.field == "interior.interference" && i.severity == Severity::Provisional)
        );
        assert!(
            s.design()
                .parts
                .iter()
                .all(|p| !p.ready && p.machining.is_empty())
        );
        let mut resolved = s.project().clone();
        resolved.plywood_defaults = None;
        assert!(s.apply(s.preview_project(resolved)).is_err());
        for (depth, elevation) in [("-1", "5"), ("20", "-1"), ("20", "100")] {
            let mut invalid = s.project().clone();
            invalid.cabinet_mut("base").unwrap().sections[0]
                .shelves
                .truncate(1);
            let shelf = &mut invalid.cabinet_mut("base").unwrap().sections[0].shelves[0];
            shelf.depth = l(depth);
            shelf.elevation = l(elevation);
            assert!(s.apply(s.preview_project(invalid)).is_err());
        }
    }
}

#[test]
fn adjustable_pin_supports_require_resolved_geometry_through_session() {
    let mut p = legacy_fixture();
    p.cabinet_mut("upper").unwrap().sections[0]
        .shelves
        .push(Shelf {
            id: "adjustable".into(),
            kind: ShelfKind::Adjustable,
            elevation: l("12"),
            depth: l("10"),
        });
    let pin = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::ShelfPin)
        .unwrap();
    pin.verified = true;
    pin.pin = Some(PinRules {
        diameter: l("1/4"),
        depth: l("1/4"),
        front_offset: l("2"),
        rear_offset: l("2"),
    });
    let mut s = Session::new(p);
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error)
    );
    assert!(
        s.design()
            .parts
            .iter()
            .any(|p| p.machining.iter().any(|m| m.kind == "shelf_pin"))
    );
    let mut missing = s.project().clone();
    unavailable(&mut missing, MaterialRole::Case);
    s.apply(s.preview_project(missing)).unwrap();
    assert!(
        s.design()
            .issues
            .iter()
            .any(|i| i.field == "shelf_pin_id" && i.severity == Severity::Provisional)
    );
    assert!(
        s.design()
            .parts
            .iter()
            .filter(|p| matches!(p.role.as_str(), "shelf" | "case-side" | "partition"))
            .all(|p| !p.ready && p.machining.is_empty())
    );
    // A shelf outside known cabinet bounds is invalid with either stock state.
    for resolved in [false, true] {
        let mut invalid = s.project().clone();
        if resolved {
            invalid.plywood_defaults = None;
        }
        invalid.cabinet_mut("upper").unwrap().sections[0].shelves[0].elevation = l("100");
        assert!(s.apply(s.preview_project(invalid)).is_err());
    }
}

#[test]
fn unresolved_stock_preserves_known_inset_setback_and_recess_bounds() {
    for scenario in ["inset", "rear", "brace", "bottom"] {
        let mut p = if scenario == "brace" {
            fixture()
        } else {
            legacy_fixture()
        };
        let id = if scenario == "brace" { "base" } else { "upper" };
        if scenario == "bottom" {
            let mut c = Cabinet::preset(CabinetKind::Base, "Base");
            c.id = id.into();
            c.sections[0].fronts[0].drawer_height = Some(l("4"));
            p.rooms[0].runs[0].cabinets = vec![c];
        }
        let mut s = Session::new(p);
        let role = match scenario {
            "inset" => MaterialRole::Case,
            "bottom" => MaterialRole::DrawerBottom,
            _ => MaterialRole::Back,
        };
        let mut missing = s.project().clone();
        unavailable(&mut missing, role);
        // These fail only with illustrative stock added; they remain planning choices.
        let mut profile = missing.profiles[0].clone();
        match scenario {
            "inset" => profile.case_inset_left = l("1"),
            "rear" => profile.back_setback = l("11 1/8"),
            "brace" => profile.back_setback = l("3 7/8"),
            "bottom" => profile.drawer_bottom_recess = l("3 7/8"),
            _ => unreachable!(),
        }
        missing.cabinet_mut(id).unwrap().profile_override = Some(profile);
        s.apply(s.preview_project(missing)).unwrap();
        let mut resolved = s.project().clone();
        resolved.plywood_defaults = None;
        assert!(
            s.apply(s.preview_project(resolved)).is_err(),
            "{scenario}: resolved fit"
        );
        let mut invalid = s.project().clone();
        let profile = invalid
            .cabinet_mut(id)
            .unwrap()
            .profile_override
            .as_mut()
            .unwrap();
        let field = match scenario {
            "inset" => {
                profile.case_inset_left = l("2");
                "case_inset"
            }
            "rear" => {
                profile.back_setback = l("12");
                "joinery"
            }
            "brace" => {
                profile.back_setback = l("4 1/8");
                "joinery"
            }
            "bottom" => {
                profile.drawer_bottom_recess = l("4");
                "drawer_bottom"
            }
            _ => unreachable!(),
        };
        assert!(
            sawdraft::engine::calculate(&invalid)
                .issues
                .iter()
                .any(|i| i.field == field && i.severity == Severity::Error),
            "{scenario}: expected {field}"
        );
        let preview = s.preview_project(invalid);
        assert!(s.apply(preview).is_err());
    }
}
