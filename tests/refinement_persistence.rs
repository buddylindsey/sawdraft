use cabinet_designer::{application::Session, engine, layout, model::*, persistence};
#[test]
fn version_two_layout_intent_survives_save_reopen_and_rejects_bad_links() {
    let mut p =
        persistence::parse_project(include_str!("../examples/layout-refinements.cabinet.json"))
            .unwrap();
    let r = &mut p.rooms[0].runs[0];
    r.appliance_openings[1]
        .enclosure_panels
        .push(EnclosurePanel {
            id: "fridge-side".into(),
            side: Alignment::Left,
            material_id: "ply34".into(),
            height: l("96"),
            depth: l("30"),
            mount_height: l("0"),
            verified: false,
            source: "Planning only".into(),
        });
    r.appliance_openings[1].door_swing_zones.push(Zone {
        name: "Door/service reserve".into(),
        x: l("0"),
        y: l("30"),
        z: l("0"),
        width: l("36"),
        depth: l("12"),
        height: l("72"),
    });
    r.cabinets[0].height_locked = true;
    r.cabinets[0].sections[0].fronts[0].opening_height = Some(l("8"));
    let mut run = Run::new("Built-in", RunKind::Wall);
    run.id = "builtin-run".into();
    run.length = l("72");
    run.y = l("80");
    p.rooms[0].runs.push(run);
    p = layout::add_built_in(&p, "builtin-run").unwrap();
    let group = p.rooms[0].runs[1].built_ins[0].id.clone();
    p = layout::add_built_in_column(&p, &group).unwrap();
    let path = std::env::temp_dir().join(format!("refinement-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(&p, &path).unwrap();
    let reopened = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(p, reopened);
    assert_eq!(
        serde_json::to_value(engine::calculate(&p)).unwrap(),
        serde_json::to_value(engine::calculate(&reopened)).unwrap()
    );
    let mut invalid = p.clone();
    invalid.rooms[0].runs[0]
        .cabinets
        .last_mut()
        .unwrap()
        .above_appliance
        .as_mut()
        .unwrap()
        .opening_id = "missing".into();
    assert!(
        persistence::parse_project(&serde_json::to_string(&invalid).unwrap())
            .unwrap_err()
            .contains("link")
    );
    let doc = persistence::cabinet_document(&p, "example-fridge-upper").unwrap();
    assert!(doc.cabinet.above_appliance.is_none());
    assert_eq!(
        doc,
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap()
    );
}
#[test]
fn front_and_opening_height_locks_survive_resize_and_impossible_locks_are_visible() {
    let mut p =
        persistence::parse_project(include_str!("../examples/layout-refinements.cabinet.json"))
            .unwrap();
    let id = p.rooms[0].runs[0].cabinets[0].id.clone();
    p.cabinet_mut(&id).unwrap().sections[0].fronts[0].opening_height = Some(l("8"));
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    next.cabinet_mut(&id).unwrap().height = l("38");
    s.apply(s.preview_project(next)).unwrap();
    let front = &s.project().cabinet(&id).unwrap().2.sections[0].fronts[0];
    let opening = s
        .design()
        .openings
        .iter()
        .find(|o| o.front_id == front.id)
        .unwrap();
    assert_eq!(opening.height, l("8"));
    let mut invalid_project = s.project().clone();
    let fronts = &mut invalid_project.cabinet_mut(&id).unwrap().sections[0].fronts;
    for f in fronts {
        f.opening_height = Some(l("30"));
    }
    let invalid = engine::calculate(&invalid_project);
    assert!(
        invalid
            .issues
            .iter()
            .any(|i| i.entity_id == id && i.severity == Severity::Error)
    );
    assert!(
        !invalid
            .parts
            .iter()
            .filter(|p| p.cabinet_id == id && p.role != "platform")
            .any(|p| p.ready)
    );
}

#[test]
fn standalone_import_preserves_custom_and_disabled_base_carcass_height() {
    let source =
        persistence::parse_project(include_str!("../examples/layout-refinements.cabinet.json"))
            .unwrap();
    let id = source.rooms[0].runs[0].cabinets[0].id.clone();
    for base in [Some(l("5")), None] {
        let mut source = source.clone();
        layout::materialize_platforms(&mut source);
        let own = &mut source.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0];
        own.platform.enabled = base.is_some();
        own.platform.height = base.unwrap_or(l("4"));
        let doc = persistence::cabinet_document(&source, &id).unwrap();
        assert_eq!(
            doc.source_platform.as_ref().unwrap().enabled,
            base.is_some()
        );
        let mut target = cabinet_designer::defaults::empty_project();
        let run = Run::new("Import target", RunKind::Wall);
        let runid = run.id.clone();
        let roomid = target.rooms[0].id.clone();
        target.rooms[0].runs.push(run);
        let session = Session::new(target);
        let preview = session
            .preview_import(&serde_json::to_string(&doc).unwrap(), &roomid, &runid)
            .unwrap();
        let imported = &preview.project().rooms[0].runs[0].cabinets[0];
        assert_eq!(
            imported.height
                - cabinet_designer::placement::base_height(
                    &preview.project().rooms[0].runs[0],
                    imported
                ),
            source.cabinet(&id).unwrap().2.height - base.unwrap_or(l("0"))
        );
    }
}
#[test]
fn imported_kick_plate_prefix_cannot_alias_another_cabinet() {
    let mut p =
        persistence::parse_project(include_str!("../examples/layout-refinements.cabinet.json"))
            .unwrap();
    layout::materialize_platforms(&mut p);
    let first = p.rooms[0].runs[0].platform_spans.as_ref().unwrap()[0]
        .part_prefix
        .clone();
    let mut run = Run::new("Other run", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Base, "Other");
    c.offset = l("0");
    run.cabinets.push(c);
    p.rooms[0].runs.push(run);
    layout::materialize_platforms(&mut p);
    p.rooms[0].runs[1].platform_spans.as_mut().unwrap()[0].part_prefix = first;
    assert!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap())
            .unwrap_err()
            .contains("canonical part prefix")
    );
}
#[test]
fn linked_alignment_persists_and_gap_preview_explains_dimensions_and_costs() {
    let mut p =
        persistence::parse_project(include_str!("../examples/layout-refinements.cabinet.json"))
            .unwrap();
    p.cabinet_mut("example-fridge-upper").unwrap().width = l("30");
    let next = layout::align_cabinet(
        &p,
        "example-fridge-upper",
        "example-fridge",
        Alignment::Right,
    )
    .unwrap();
    let mut session = Session::new(p);
    session.apply(session.preview_project(next)).unwrap();
    assert_eq!(
        session
            .project()
            .cabinet("example-fridge-upper")
            .unwrap()
            .2
            .offset,
        l("102")
    );
    let mut p = cabinet_designer::defaults::empty_project();
    let mut run = Run::new("Gap", RunKind::Wall);
    run.length = l("61");
    run.fitting_allowance = l("0");
    let runid = run.id.clone();
    p.rooms[0].runs.push(run);
    let gap = layout::gaps(&p, &runid, 0, l("0"), l("36"))[0].clone();
    let proposed = layout::suggest_gap(&p, &gap, true).unwrap();
    let preview = Session::new(p).preview_project(proposed);
    assert_eq!(
        preview
            .summary()
            .iter()
            .filter(|s| s.contains("30 1/2 in wide"))
            .count(),
        2
    );
    assert!(
        preview
            .summary()
            .iter()
            .any(|s| s.contains("Remaining gaps") && s.contains("none"))
    );
    assert!(
        preview
            .summary()
            .iter()
            .any(|s| s.contains("purchase estimate") || s.contains("Purchase estimate INCOMPLETE"))
    );
}
