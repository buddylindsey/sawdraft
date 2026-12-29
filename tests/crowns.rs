use sawdraft::{
    application::{Session, calculate_safely, scoped_export},
    bookcase, crown, defaults, layout,
    measure::Length,
    model::*,
    persistence, planning,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].depth = n("180");
    p.rooms[0].ceiling = n("108");
    let mut r = Run::new("Library and uppers", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("180");
    r.fitting_allowance = Length::ZERO;
    r.ceiling_allowance = Length::ZERO;
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Kitchen upper");
    upper.id = "upper".into();
    upper.width = n("36");
    upper.mount_height = n("54");
    upper.height = n("54");
    r.cabinets.push(upper);
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn all_styles_reserve_exactly_once_and_none_restores_the_automatic_case() {
    for style in [
        CrownStyle::SquareStepped,
        CrownStyle::AngledShaker,
        CrownStyle::SoftCove,
    ] {
        let mut original = fixture();
        original.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
        let p = crown::configure(&original, "upper", Some(CrownSpec::planning(style))).unwrap();
        assert_eq!(original.cabinet("upper").unwrap().2.height, n("54"));
        assert_eq!(p.cabinet("upper").unwrap().2.height, n("50"));
        let mut session = Session::new(p);
        for _ in 0..3 {
            session
                .apply(session.preview_project(session.project().clone()))
                .unwrap();
        }
        assert_eq!(
            session.project().cabinet("upper").unwrap().2.height,
            n("50")
        );
        let mut shorter = session.project().clone();
        shorter.rooms[0].runs[0].ceiling_override = Some(n("96"));
        session.apply(session.preview_project(shorter)).unwrap();
        assert_eq!(
            session.project().cabinet("upper").unwrap().2.height,
            n("38")
        );
        let none = crown::configure(session.project(), "upper", None).unwrap();
        assert_eq!(none.cabinet("upper").unwrap().2.height, n("42"));
        assert_eq!(
            none.cabinet("upper").unwrap().2.sections[0].id,
            original.cabinet("upper").unwrap().2.sections[0].id
        );
    }
}
#[test]
fn bookcases_keep_one_group_owner_and_real_boxes_below_the_crown() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.clear();
    let mut base = Cabinet::preset(CabinetKind::Base, "Base");
    base.id = "base".into();
    base.width = n("36");
    base.height = n("35");
    p.rooms[0].runs[0].cabinets.push(base);
    let (p, id) = bookcase::add(&p, "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let p = crown::configure(
        &p,
        &id,
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let (_, _, g, c) = bookcase::group(&p, &id).unwrap();
    assert_eq!(g.height, n("108"));
    assert_eq!(c.height, n("68"));
    assert_eq!(c.mount_height, n("36"));
    assert!(c.crown.is_none());
    assert!(g.crown.is_some());
    let (p, floor) = bookcase::add(&p, "wall", 0, n("60"), n("36"), None).unwrap();
    let p = crown::configure(&p, &floor, Some(CrownSpec::planning(CrownStyle::SoftCove))).unwrap();
    let (_, run, g, _) = bookcase::group(&p, &floor).unwrap();
    assert_eq!(g.height, n("108"));
    assert_eq!(g.base_height, n("4"));
    assert_eq!(g.columns[0].modules.len(), 2);
    assert_eq!(
        p.cabinet(&g.columns[0].modules[0]).unwrap().2.height,
        n("54")
    );
    assert_eq!(
        p.cabinet(&g.columns[0].modules[1]).unwrap().2.height,
        n("50")
    );
    assert_eq!(
        run.platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .filter(|s| s.members.contains(&floor))
            .count(),
        1
    );
    let requirement = crown::requirements(&p)
        .into_iter()
        .find(|c| c.owner_id == g.id)
        .unwrap();
    assert_eq!(requirement.bottom, n("104"));
    let top = g.columns[0].modules[1].clone();
    let doc = persistence::cabinet_document(&p, &top).unwrap();
    assert_eq!(
        doc.cabinet.crown.as_ref().unwrap().style,
        CrownStyle::SoftCove
    );
    assert!(doc.cabinet.bookcase.is_none());
}
#[test]
fn square_door_stacks_and_fridge_uppers_keep_crown_only_at_the_actual_top() {
    let p = fixture();
    let p = crown::configure(
        &p,
        "upper",
        Some(CrownSpec::planning(CrownStyle::AngledShaker)),
    )
    .unwrap();
    let p = planning::stack_upper(&p, "upper", DoorInfill::Wood).unwrap();
    let mut s = Session::new(p);
    s.apply(s.preview_project(s.project().clone())).unwrap();
    let top = s.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.square_top_doors)
        .unwrap();
    assert!(s.project().cabinet("upper").unwrap().2.crown.is_none());
    assert!(top.crown.is_some());
    assert_eq!(top.height, n("18 15/16"));
    assert_eq!(s.project().cabinet("upper").unwrap().2.height, n("31 1/16"));
    assert_eq!(top.mount_height + top.height + n("4"), n("108"));
    let mut p = fixture();
    let mut fridge =
        sawdraft::appliances::preset(ApplianceKind::Refrigerator, &p.rooms[0].runs[0], 0, n("96"));
    fridge.id = "fridge".into();
    fridge.height = n("84");
    p.rooms[0].runs[0].appliance_openings.push(fridge);
    let p = layout::add_fridge_upper(&p, "fridge").unwrap();
    let linked = p.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.above_appliance.is_some())
        .unwrap()
        .id
        .clone();
    let p = crown::configure(&p, &linked, Some(CrownSpec::planning(CrownStyle::SoftCove))).unwrap();
    assert_eq!(p.cabinet(&linked).unwrap().2.height, n("20"));
    assert_eq!(p.cabinet(&linked).unwrap().2.mount_height, n("84"));
}
#[test]
fn manual_locks_and_projection_conflicts_reject_without_partial_changes() {
    let mut p = fixture();
    p.rooms[0].runs[0].auto_upper_height = false;
    let before = p.clone();
    assert!(
        crown::configure(&p, "upper", Some(CrownSpec::planning(CrownStyle::SoftCove))).is_err()
    );
    assert_eq!(p, before);
    p.cabinet_mut("upper").unwrap().height = n("40");
    let p = crown::configure(&p, "upper", Some(CrownSpec::planning(CrownStyle::SoftCove))).unwrap();
    assert_eq!(p.cabinet("upper").unwrap().2.height, n("40"));
    let mut locked = fixture();
    locked.cabinet_mut("upper").unwrap().height_locked = true;
    assert!(
        crown::configure(
            &locked,
            "upper",
            Some(CrownSpec::planning(CrownStyle::SoftCove))
        )
        .is_err()
    );
    let mut wall = fixture();
    wall.rooms[0].runs[0].y = n("3/4");
    assert!(
        crown::configure(
            &wall,
            "upper",
            Some(CrownSpec::planning(CrownStyle::SoftCove))
        )
        .is_ok()
    );
    // Local trim extensions still cannot exceed the measured wall length.
    wall.cabinet_mut("upper").unwrap().offset = n("170");
    assert!(
        crown::configure(
            &wall,
            "upper",
            Some(CrownSpec::planning(CrownStyle::SoftCove))
        )
        .is_err()
    );
    let mut invalid = CrownSpec::planning(CrownStyle::SoftCove);
    invalid.height = n("0");
    assert!(crown::configure(&fixture(), "upper", Some(invalid)).is_err());
}
#[test]
fn adjacent_matching_crowns_count_exposed_returns_once_and_remain_provisional() {
    use sawdraft::{cutting, drawing, estimate};
    let mut p = fixture();
    p.cabinet_mut("upper").unwrap().offset = n("12");
    let mut second = p.cabinet("upper").unwrap().2.clone();
    second.id = "second".into();
    second.sections[0].id = "second-section".into();
    second.sections[0].fronts[0].id = "second-front".into();
    second.offset = n("48");
    p.rooms[0].runs[0].cabinets.push(second);
    let p = crown::configure(
        &p,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let p = crown::configure(
        &p,
        "second",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let d = calculate_safely(&p);
    assert_eq!(d.crowns.len(), 2);
    assert_eq!(
        d.crowns
            .iter()
            .map(|c| c.coverage)
            .fold(Length::ZERO, |a, b| a + b),
        n("100")
    );
    assert!(!d.crowns[0].right_return);
    assert!(!d.crowns[1].left_return);
    assert!(!d.parts.iter().any(|part| part.role.contains("crown")));
    let e = estimate::estimate(&p, &d, &cutting::optimize(&p, &d));
    assert!(e.purchase_total_cents.is_none());
    assert!(e.issues.iter().any(|i| i.contains("Square stepped")));
    let (_, scoped) = scoped_export(&p, &d, "cabinet", "second").unwrap();
    assert_eq!(scoped.crowns.len(), 1);
    assert!(scoped.issues.iter().any(|i| i.entity_id == "second/crown"));
    let scene = drawing::elevation_scene(&p, &d, "wall", 0, None, true);
    assert_eq!(
        scene
            .shapes
            .iter()
            .filter(
                |shape| matches!(shape,drawing::Shape::Polygon{id:Some(id),..} if id=="crown:upper")
            )
            .count(),
        3
    );
}
#[test]
fn old_contracts_migrate_without_crown_and_new_contract_roundtrips_strictly() {
    let mut original = fixture();
    original.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    let mut old = serde_json::to_value(&original).unwrap();
    old["format_version"] = 8.into();
    let parsed = persistence::parse_project(&old.to_string()).unwrap();
    assert_eq!(parsed.format_version, 24);
    assert_eq!(parsed.rooms, original.rooms);
    let p = crown::configure(
        &original,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SoftCove)),
    )
    .unwrap();
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    let doc = persistence::cabinet_document(&p, "upper").unwrap();
    assert_eq!(doc.format_version, 14);
    assert_eq!(
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap())
            .unwrap()
            .cabinet
            .crown,
        doc.cabinet.crown
    );
    let mut bad = serde_json::to_value(&p).unwrap();
    bad["rooms"][0]["runs"][0]["cabinets"][0]["crown"]["style"] = "ornate_unknown".into();
    assert!(persistence::parse_project(&bad.to_string()).is_err());
    let mut bad = serde_json::to_value(&p).unwrap();
    bad["format_version"] = 8.into();
    assert!(persistence::parse_project(&bad.to_string()).is_err());
}

#[test]
fn crown_keeps_legacy_group_allowances_and_survives_split_duplicate_and_undo() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.clear();
    let (p, id) = bookcase::add(&p, "wall", 0, n("12"), n("36"), None).unwrap();
    let p = crown::configure(&p, &id, Some(CrownSpec::planning(CrownStyle::AngledShaker))).unwrap();
    let mut p = p;
    let gid = bookcase::group(&p, &id).unwrap().2.id.clone();
    p.rooms[0].runs[0]
        .built_ins
        .iter_mut()
        .find(|g| g.id == gid)
        .unwrap()
        .top_trim = n("2");
    bookcase::normalize(&mut p, None).unwrap();
    assert_eq!(crown::requirements(&p)[0].bottom, n("102"));
    assert_eq!(bookcase::group(&p, &id).unwrap().2.top_trim, n("2"));
    let p = bookcase::split(&p, &id).unwrap();
    assert_eq!(crown::requirements(&p).len(), 1);
    let (copy, new_id) = bookcase::duplicate(&p, &id).unwrap();
    let (_, _, g, _) = bookcase::group(&copy, &new_id).unwrap();
    assert_eq!(g.crown.as_ref().unwrap().style, CrownStyle::AngledShaker);
    assert_ne!(g.id, gid);
    assert_eq!(crown::requirements(&copy).len(), 2);
    let mut s = Session::new(p);
    let old = s.project().clone();
    let changed = crown::configure(s.project(), &id, None).unwrap();
    s.apply(s.preview_project(changed)).unwrap();
    assert!(bookcase::group(s.project(), &id).unwrap().2.crown.is_none());
    s.undo();
    assert_eq!(s.project().rooms, old.rooms);
    let mut upper = fixture();
    sawdraft::upper_layout::split_uppers(&mut upper, "wall").unwrap();
    let top = upper.rooms[0].runs[0]
        .cabinets
        .iter()
        .max_by_key(|c| c.stack_order)
        .unwrap()
        .id
        .clone();
    let upper = crown::configure(
        &upper,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    assert!(upper.cabinet("upper").unwrap().2.crown.is_none());
    assert!(upper.cabinet(&top).unwrap().2.crown.is_some());
}
#[test]
fn trim_requirements_export_without_fabricated_parts_and_started_case_changes_have_impacts() {
    use sawdraft::export;
    let p = crown::configure(
        &fixture(),
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let mut s = Session::new(p);
    let side = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "upper" && p.role == "case-side" && p.ready)
        .unwrap()
        .id
        .clone();
    s.mark_progress(&side, BuildState::Cut).unwrap();
    let record = s.project().progress[&side].clone();
    let same = crown::configure(
        s.project(),
        "upper",
        Some(CrownSpec::planning(CrownStyle::SoftCove)),
    )
    .unwrap();
    let v = s.preview_project(same);
    assert!(!v.impacts().iter().any(|i| i.part_id == side));
    s.apply(v).unwrap();
    let mut taller = CrownSpec::planning(CrownStyle::SoftCove);
    taller.height = n("6");
    let changed = crown::configure(s.project(), "upper", Some(taller)).unwrap();
    let v = s.preview_project(changed);
    assert!(v.impacts().iter().any(|i| i.part_id == side));
    s.apply(v).unwrap();
    assert_eq!(s.project().progress[&side], record);
    let dir = std::env::temp_dir().join(format!("crown-export-{}", uuid::Uuid::new_v4()));
    let source = s.report_source();
    let files = export::export_all(&source, &dir).unwrap();
    let csv = std::fs::read_to_string(
        files
            .iter()
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name == "crown-requirements.csv")
            })
            .unwrap(),
    )
    .unwrap();
    assert!(csv.contains("Soft cove crown"));
    assert!(csv.contains("provisional trim requirement"));
    assert!(csv.contains("6 in"));
    assert!(
        s.design()
            .parts
            .iter()
            .all(|part| !part.id.ends_with("/crown"))
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn crown_detects_a_measured_opening_above_a_short_manual_upper() {
    let mut p = fixture();
    p.rooms[0].runs[0].auto_upper_height = false;
    p.cabinet_mut("upper").unwrap().height = n("40");
    let r = p.rooms[0].runs[0].clone();
    p.rooms[0].obstacles.push(Obstacle {
        wall_face: None,
        id: "high-window".into(),
        name: "High window".into(),
        kind: ObstacleKind::Window,
        x: r.x + n("6"),
        y: r.y,
        width: n("24"),
        depth: n("1"),
        z: n("95"),
        height: n("8"),
        clearance: Length::ZERO,
    });
    let before = p.clone();
    assert!(
        crown::configure(
            &p,
            "upper",
            Some(CrownSpec::planning(CrownStyle::AngledShaker))
        )
        .unwrap_err()
        .contains("window")
    );
    assert_eq!(p, before);
}

#[test]
fn close_crowns_constrain_their_wall_but_other_walls_are_independent() {
    let mut p = fixture();
    p.cabinet_mut("upper").unwrap().offset = n("12");
    let mut b = Cabinet::preset(CabinetKind::Upper, "Neighbor");
    b.id = "neighbor".into();
    b.offset = n("49");
    b.width = n("36");
    b.mount_height = n("54");
    b.height = n("54");
    p.rooms[0].runs[0].cabinets.push(b);
    let p = crown::configure(
        &p,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let before = p.clone();
    assert!(
        crown::configure(
            &p,
            "neighbor",
            Some(CrownSpec::planning(CrownStyle::SquareStepped))
        )
        .unwrap_err()
        .contains("crown envelopes overlap")
    );
    assert_eq!(p, before);
    // A different wall never constrains this crown, even at overlapping legacy coordinates.
    let mut p = fixture();
    let mut second = Run::new("Crossing cabinet", RunKind::Wall);
    second.id = "second-run".into();
    second.x = n("49");
    second.y = n("12");
    second.length = n("60");
    second.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Upper, "Other run upper");
    c.id = "other".into();
    c.width = n("30");
    c.mount_height = n("54");
    c.height = n("54");
    second.cabinets.push(c);
    p.rooms[0].runs.push(second);
    let mut spec = CrownSpec::planning(CrownStyle::SoftCove);
    spec.projection = n("2");
    assert!(crown::configure(&p, "upper", Some(spec)).is_ok());
    // Crown envelopes on different elevations also remain independent.
    p.rooms[0].runs[1].x = n("49");
    p.cabinet_mut("other").unwrap().height = n("50");
    p.cabinet_mut("other").unwrap().crown = Some(CrownSpec::planning(CrownStyle::AngledShaker));
    let mut spec = CrownSpec::planning(CrownStyle::SoftCove);
    spec.projection = n("1");
    p.rooms[0].runs[1].x = n("48 1/2");
    assert!(crown::configure(&p, "upper", Some(spec)).is_ok());
}

#[test]
fn portable_crown_import_has_a_fresh_owner_and_preserves_the_case_and_top_fit() {
    let source = crown::configure(
        &fixture(),
        "upper",
        Some(CrownSpec::planning(CrownStyle::SoftCove)),
    )
    .unwrap();
    let doc = persistence::cabinet_document(&source, "upper").unwrap();
    let target = fixture();
    let room = target.rooms[0].id.clone();
    let mut session = Session::new(target);
    let input = serde_json::to_string(&doc).unwrap();
    let preview = session.preview_import(&input, &room, "wall").unwrap();
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    session.apply(preview).unwrap();
    let imported = session.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.id != "upper" && c.crown.is_some())
        .unwrap();
    assert_eq!(imported.height, n("50"));
    assert_eq!(imported.mount_height, n("54"));
    let owner = crown::owner(session.project(), &imported.id).unwrap();
    assert_eq!(owner.id, imported.id);
    assert_eq!(session.design().crowns.len(), 1);
    assert_eq!(session.design().crowns[0].cabinet_id, imported.id);
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(session.project()).unwrap())
            .unwrap()
            .rooms,
        session.project().rooms
    );
    let mut original = fixture();
    original.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    let mut old_doc = persistence::cabinet_document(&original, "upper").unwrap();
    // Match the frozen v5 template's fields before comparing migration output.
    old_doc.cabinet.finish_panels = None;
    let mut value = serde_json::to_value(&old_doc).unwrap();
    value["format_version"] = 5.into();
    let upgraded = persistence::parse_cabinet(&value.to_string()).unwrap();
    assert_eq!(upgraded.format_version, 14);
    assert_eq!(upgraded.cabinet, old_doc.cabinet);
    let mut floor = fixture();
    floor.rooms[0].runs[0].cabinets.clear();
    let (floor, id) = bookcase::add(&floor, "wall", 0, n("12"), n("36"), None).unwrap();
    let mut locked = floor.clone();
    for c in &mut locked.rooms[0].runs[0].cabinets {
        c.height_locked = true;
    }
    assert!(
        crown::configure(
            &locked,
            &id,
            Some(CrownSpec::planning(CrownStyle::SquareStepped))
        )
        .is_err()
    );
    assert_eq!(floor.rooms[0].runs[0].built_ins[0].crown, None);
}
