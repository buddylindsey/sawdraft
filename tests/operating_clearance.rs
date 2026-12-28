use sawdraft::{clearance, defaults, layout, measure::Length, model::*};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> (Project, String, String) {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Straight", RunKind::Wall);
    r.x = l("12");
    r.y = l("36");
    r.length = l("120");
    r.fitting_allowance = l("1/2");
    let mut c = Cabinet::preset(CabinetKind::Base, "A");
    c.width = l("30");
    c.offset = l("0");
    let id = c.id.clone();
    r.cabinets.push(c);
    let run = r.id.clone();
    p.rooms[0].runs.push(r);
    (p, id, run)
}
fn reserve(id: &str, side: ClearanceSide, width: &str) -> OperatingClearance {
    OperatingClearance {
        id: new_id("clearance"),
        cabinet_id: id.into(),
        side,
        adjacent_object_id: None,
        reserved_width: l(width),
        required_gap: l(width),
        opening_degrees: Some(90),
        pull_projection: l("0"),
        source: "Measured mock site; hinge product installation sheet".into(),
        applicability: "This selected front, hinge and opening angle only".into(),
        site_condition: "Straight wall, measured from closed installed end".into(),
        verified_input_basis: None,
    }
}
#[test]
fn worked_run_width_panels_and_right_total_reserve() {
    let (mut p, id, run) = fixture();
    let c = p.cabinet_mut(&id).unwrap();
    c.width = l("118");
    c.offset = l("3/4");
    c.surfaces.left = Surface::PlainPanel;
    c.surfaces.right = Surface::PlainPanel;
    let chain = clearance::width_chain(&p, &run, 0, l("0"), l("36")).unwrap();
    assert_eq!(chain.occupied, l("120"));
    assert_eq!(chain.remaining, l("0"));
    assert!(layout::conflicts(&p, &run).is_empty());
    assert_eq!(p.cabinet(&id).unwrap().2.width, l("118"));
}
#[test]
fn reserves_participate_in_gaps_and_share_end_fillers() {
    let (mut p, id, run) = fixture();
    p.rooms[0].runs[0].filler_left = l("2");
    p.cabinet_mut(&id).unwrap().offset = l("2");
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Left, "2"));
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Right, "3"));
    assert!(layout::conflicts(&p, &run).is_empty());
    let gaps = layout::gaps(&p, &run, 0, l("0"), l("36"));
    assert_eq!(gaps[0].start, l("35"));
    let chain = clearance::width_chain(&p, &run, 0, l("0"), l("36")).unwrap();
    assert_eq!(chain.occupied, l("35 1/2"));
    let fitted = layout::fit_run(&p, &run).unwrap();
    assert_eq!(fitted.cabinet(&id).unwrap().2.offset, l("2"));
    assert!(layout::conflicts(&fitted, &run).is_empty());
}
#[test]
fn closed_fit_does_not_verify_operation_and_geometry_changes_stale_evidence() {
    let (mut p, id, run) = fixture();
    assert!(layout::conflicts(&p, &run).is_empty());
    assert!(
        clearance::issues(&p)
            .iter()
            .any(|i| i.severity == Severity::Provisional)
    );
    let mut rec = reserve(&id, ClearanceSide::Right, "2");
    rec.verified_input_basis = Some(clearance::verification_basis(&p, &rec));
    p.operating_clearances.push(rec);
    assert!(
        !clearance::issues(&p)
            .iter()
            .any(|i| i.message.contains("inputs changed"))
    );
    p.revision += 1;
    assert!(
        !clearance::issues(&p)
            .iter()
            .any(|i| i.message.contains("inputs changed"))
    );
    p.cabinet_mut(&id).unwrap().width = l("31");
    assert!(
        clearance::issues(&p)
            .iter()
            .any(|i| i.message.contains("inputs changed"))
    );
}
#[test]
fn inherited_finish_geometry_changes_stale_confirmed_clearance_through_session() {
    use sawdraft::application::Session;

    for disable in [false, true] {
        let (mut p, id, _) = fixture();
        p.profiles[0].case_inset_right = Length::ZERO;
        let c = p.cabinet_mut(&id).unwrap();
        c.offset = l("12");
        c.surfaces.right = Surface::Unfinished;
        c.finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                right: FinishFaceMode::Cover,
                ..Default::default()
            },
            ..Default::default()
        });
        let mut measured = p.material("ply14").unwrap().clone();
        measured.id = "measured-finish".into();
        measured.thickness = l("3/16");
        measured.rough_thickness = l("3/16");
        p.materials.push(measured);
        p.finish_panels = Some(FinishPanelSettings {
            enabled: true,
            material: PlywoodChoice::MaterialId("ply14".into()),
            trim_allowance: l("1/8"),
        });
        let mut session = Session::new(p);
        let stile_id = format!("{id}/frame-right");
        session.record_part_quantities(&stile_id, 1, 0).unwrap();
        let work = session.project().progress[&stile_id].clone();
        let mut record = reserve(&id, ClearanceSide::Right, "2");
        record.verified_input_basis =
            Some(clearance::verification_basis(session.project(), &record));
        let mut confirmed = session.project().clone();
        confirmed.operating_clearances.push(record.clone());
        session.apply(session.preview_project(confirmed)).unwrap();
        assert!(
            clearance::issues(session.project())
                .iter()
                .all(|i| { i.entity_id != id || !i.message.contains("inputs changed") })
        );
        let captured = session.report_source();
        let before = session.project().clone();
        assert_eq!(
            clearance::installed_interval(&before, before.cabinet(&id).unwrap().2).1,
            l("42 1/4")
        );

        // Only inherited project intent changes: both materials already exist,
        // and cabinet, site and recorded clearance inputs remain identical.
        let mut next = before.clone();
        let finish = next.finish_panels.as_mut().unwrap();
        if disable {
            finish.enabled = false;
        } else {
            finish.material = PlywoodChoice::MaterialId("measured-finish".into());
        }
        let preview = session.preview_project(next);
        assert_eq!(session.project(), &before, "preview must be read only");
        assert!(
            preview.blocking_errors().is_empty(),
            "{:?}",
            preview.blocking_errors()
        );
        assert!(clearance::geometry_issues(preview.project()).is_empty());
        assert!(preview.impacts().iter().any(|i| i.part_id == stile_id));
        session.apply(preview).unwrap();
        let after = session.project();
        assert_eq!(
            clearance::installed_interval(after, after.cabinet(&id).unwrap().2).1,
            l(if disable { "42" } else { "42 3/16" })
        );
        assert!(
            clearance::issues(after).iter().any(|i| {
                i.entity_id == id
                    && i.severity == Severity::Provisional
                    && i.message.contains("inputs changed")
            }),
            "inherited finish geometry must invalidate confirmed operating evidence"
        );
        assert_eq!(after.operating_clearances, vec![record]);
        assert_eq!(after.progress[&stile_id], work);
        assert!(after.build_history.iter().any(|h| {
            h.part_id == stile_id
                && Some(&h.before) == work.original.as_ref()
                && h.cut_quantity == Some(1)
        }));
        assert_eq!(captured.project(), &before);
    }
}
#[test]
fn reserve_blocks_neighbor_and_room_obstacle() {
    let (mut p, id, run) = fixture();
    let mut c = Cabinet::preset(CabinetKind::Base, "Neighbor");
    c.offset = l("30");
    p.rooms[0].runs[0].cabinets.push(c);
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Right, "2"));
    assert!(
        layout::conflicts(&p, &run)
            .iter()
            .any(|i| i.message.contains("Neighbor"))
    );
    p.rooms[0].runs[0].cabinets.pop();
    p.operating_clearances[0].side = ClearanceSide::Front;
    p.operating_clearances[0].reserved_width = l("40");
    assert!(
        clearance::geometry_issues(&p).is_empty(),
        "A front reserve is not limited by hidden room coordinates"
    );
    p.rooms[0].obstacles.push(Obstacle {
        wall_face: Some(WallFace {
            run_id: run.clone(),
            row: 0,
        }),
        id: "owned-obstruction".into(),
        name: "Measured obstruction".into(),
        kind: ObstacleKind::Window,
        x: l("12"),
        y: l("16"),
        z: l("0"),
        width: l("10"),
        depth: l("10"),
        height: l("35"),
        clearance: l("0"),
    });
    assert!(
        clearance::geometry_issues(&p)
            .iter()
            .any(|i| i.message.contains("Measured obstruction"))
    );
}
#[test]
fn raw_stile_allowance_is_not_installed_width() {
    let (mut p, id, run) = fixture();
    let before = clearance::width_chain(&p, &run, 0, l("0"), l("36"))
        .unwrap()
        .occupied;
    p.profiles[0].edge_allowance = l("1");
    assert_eq!(
        clearance::width_chain(&p, &run, 0, l("0"), l("36"))
            .unwrap()
            .occupied,
        before
    );
    p.cabinet_mut(&id).unwrap().scribe_right = l("1");
    assert_eq!(
        clearance::width_chain(&p, &run, 0, l("0"), l("36"))
            .unwrap()
            .occupied,
        before + l("1")
    );
}
#[test]
fn fit_shares_opposing_reserves_in_one_gap() {
    let (mut p, id, run) = fixture();
    p.rooms[0].runs[0].length = l("60");
    p.rooms[0].runs[0].fitting_allowance = l("0");
    p.cabinet_mut(&id).unwrap().width = l("29");
    p.cabinet_mut(&id).unwrap().width_locked = true;
    let mut next = Cabinet::preset(CabinetKind::Base, "Second");
    next.width = l("29");
    next.width_locked = true;
    next.offset = l("31");
    let other = next.id.clone();
    p.rooms[0].runs[0].cabinets.push(next);
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Right, "2"));
    p.operating_clearances
        .push(reserve(&other, ClearanceSide::Left, "2"));
    assert!(layout::conflicts(&p, &run).is_empty());
    let fitted = layout::fit_run(&p, &run).unwrap();
    assert_eq!(fitted.cabinet(&other).unwrap().2.offset, l("31"));
}
#[test]
fn another_wall_front_reserve_does_not_block_actual_move_operation() {
    let (mut p, id, _) = fixture();
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Front, "10"));
    let mut run = Run::new("Opposite", RunKind::Wall);
    run.length = l("120");
    run.x = l("12");
    run.y = l("10");
    let mut other = Cabinet::preset(CabinetKind::Base, "Across aisle");
    other.offset = l("40");
    other.depth = l("20");
    let other_id = other.id.clone();
    run.cabinets.push(other);
    p.rooms[0].runs.push(run);
    assert!(clearance::geometry_issues(&p).is_empty());
    assert!(layout::move_cabinet(&p, &other_id, l("0")).is_ok());
}
#[test]
fn appliance_service_zone_in_another_wall_does_not_intersect_manual_reserve() {
    let (mut p, id, _) = fixture();
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Front, "10"));
    let mut run = Run::new("Other appliances", RunKind::Wall);
    run.x = l("12");
    run.y = l("10");
    let opening:ApplianceOpening=serde_json::from_value(serde_json::json!({"id":"appliance","name":"Machine","kind":"other","row":0,"offset":"40","width":"20","depth":"20","mount_height":"0","height":"34","body_width":null,"body_depth":null,"body_height":null,"clearance_left":null,"clearance_right":null,"clearance_top":null,"clearance_back":null,"model":"test","source":"site","clearances_verified":false,"reserved_space":false,"service_zones":[{"name":"Access","x":"-40","y":"16","z":"0","width":"20","depth":"10","height":"30"}],"door_swing_zones":[],"enclosure_panels":[]})).unwrap();
    run.appliance_openings.push(opening);
    p.rooms[0].runs.push(run);
    assert!(
        !clearance::geometry_issues(&p)
            .iter()
            .any(|i| i.entity_id == id && i.message.contains("service/swing"))
    );
}
#[test]
fn fitting_never_shares_reserve_from_an_unrelated_upper_band() {
    let (mut p, id, run) = fixture();
    p.rooms[0].runs[0].length = l("60");
    p.rooms[0].runs[0].fitting_allowance = l("0");
    p.cabinet_mut(&id).unwrap().width = l("20");
    p.cabinet_mut(&id).unwrap().width_locked = false;
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Right, "2"));
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Unrelated upper");
    upper.offset = l("32");
    upper.width = l("20");
    upper.mount_height = l("60");
    upper.position_locked = true;
    let upper_id = upper.id.clone();
    p.rooms[0].runs[0].cabinets.push(upper);
    p.operating_clearances
        .push(reserve(&upper_id, ClearanceSide::Left, "2"));
    p.rooms[0].runs[0]
        .appliance_openings
        .push(ApplianceOpening {
            id: new_id("opening"),
            name: "Reserved machine".into(),
            kind: ApplianceKind::Other,
            row: 0,
            offset: l("30"),
            width: l("10"),
            height: l("34"),
            depth: l("24"),
            mount_height: l("0"),
            body_width: None,
            body_depth: None,
            body_height: None,
            clearance_left: None,
            clearance_right: None,
            clearance_top: None,
            clearance_back: None,
            model: String::new(),
            source: String::new(),
            clearances_verified: false,
            reserved_space: true,
            service_zones: vec![],
            door_swing_zones: vec![],
            enclosure_panels: vec![],
        });
    let fitted = layout::fit_run(&p, &run).unwrap();
    assert_eq!(fitted.cabinet(&id).unwrap().2.width, l("28"));
}
#[test]
fn deleting_a_referenced_neighbor_preserves_owner_and_requires_new_site_check() {
    use sawdraft::application::Session;
    let (mut p, id, _) = fixture();
    let mut neighbor = Cabinet::preset(CabinetKind::Base, "Former neighbor");
    neighbor.offset = l("60");
    let other = neighbor.id.clone();
    p.rooms[0].runs[0].cabinets.push(neighbor);
    let mut record = reserve(&id, ClearanceSide::Right, "2");
    record.adjacent_object_id = Some(other.clone());
    record.verified_input_basis = Some(clearance::verification_basis(&p, &record));
    p.operating_clearances.push(record);
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    next.rooms[0].runs[0].cabinets.retain(|c| c.id != other);
    session.apply(session.preview_project(next)).unwrap();
    let record = &session.project().operating_clearances[0];
    assert_eq!(record.cabinet_id, id);
    assert!(record.adjacent_object_id.is_none());
    assert!(record.verified_input_basis.is_none());
    assert!(record.site_condition.contains("Former neighbor"));
    assert!(session.project().cabinet(&other).is_none());
}
#[test]
fn cabinet_build_scope_preserves_whole_design_operating_evidence() {
    use sawdraft::{
        application,
        build_packet::{AliasMap, BuildPacket},
        engine,
    };
    let (mut p, id, _) = fixture();
    let mut neighbor = Cabinet::preset(CabinetKind::Base, "Neighbor");
    neighbor.offset = l("60");
    p.rooms[0].runs[0].cabinets.push(neighbor);
    let mut record = reserve(&id, ClearanceSide::Front, "2");
    record.verified_input_basis = Some(clearance::verification_basis(&p, &record));
    p.operating_clearances.push(record);
    let design = engine::calculate(&p);
    let aliases = AliasMap::new(&p, &design);
    let whole = BuildPacket::new(&p, &design, &aliases);
    let before = whole
        .cabinet_sheets
        .iter()
        .find(|s| s.cabinet.id == id)
        .unwrap()
        .local_checks
        .clone();
    let (scoped, scoped_design) = application::scoped_export(&p, &design, "cabinet", &id).unwrap();
    let packet = BuildPacket::new(&scoped, &scoped_design, &aliases);
    assert_eq!(packet.cabinet_sheets[0].local_checks, before);
    assert!(
        !packet.cabinet_sheets[0]
            .local_checks
            .iter()
            .any(|s| s.contains("inputs changed"))
    );
}

#[test]
fn opposing_faces_of_one_island_still_share_operating_space_checks() {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Island", RunKind::Island);
    run.length = l("120");
    run.fitting_allowance = l("0");
    let mut front = Cabinet::preset(CabinetKind::Base, "Front");
    front.offset = l("30");
    front.width = l("30");
    let mut back = Cabinet::preset(CabinetKind::Base, "Rear");
    back.row = 1;
    back.offset = l("90");
    back.width = l("30");
    let id = back.id.clone();
    run.cabinets = vec![front, back];
    let mut machine = sawdraft::appliances::preset(ApplianceKind::Other, &run, 0, l("60"));
    machine.width = l("20");
    machine.depth = l("24");
    machine.service_zones.push(Zone {
        name: "Rear service access".into(),
        x: l("-60"),
        y: l("50"),
        z: l("0"),
        width: l("30"),
        depth: l("5"),
        height: l("30"),
    });
    run.appliance_openings.push(machine);
    p.rooms[0].runs = vec![run];
    p.operating_clearances
        .push(reserve(&id, ClearanceSide::Front, "10"));
    assert!(
        clearance::geometry_issues(&p)
            .iter()
            .any(|i| i.entity_id == id && i.message.contains("service/swing"))
    );
}
