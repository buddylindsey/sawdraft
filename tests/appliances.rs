use sawdraft::{
    appliances, application::Session, defaults, drawing, engine, layout, measure::Length, model::*,
    persistence,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn project() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Cooking wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("120");
    r.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![r];
    p
}
fn base(p: &mut Project, offset: &str, width: &str) {
    let mut c = Cabinet::preset(CabinetKind::Base, "Cooktop base");
    c.id = format!("base-{offset}");
    c.offset = n(offset);
    c.width = n(width);
    c.height = n("35");
    p.rooms[0].runs[0].cabinets.push(c);
}
#[test]
fn cooktop_can_be_added_above_a_completely_full_base_band_without_changing_parts_or_gaps() {
    let mut p = project();
    base(&mut p, "0", "60");
    base(&mut p, "60", "60");
    assert!(layout::gaps(&p, "wall", 0, Length::ZERO, n("35")).is_empty());
    let before = engine::calculate(&p);
    let o = appliances::preset(ApplianceKind::Cooktop, &p.rooms[0].runs[0], 0, n("15"));
    assert_eq!(
        (o.mount_height, o.height, o.depth),
        (n("36"), n("1"), n("21"))
    );
    let next = appliances::place(&p, "wall", &o).unwrap();
    let after = engine::calculate(&next);
    assert_eq!(
        serde_json::to_value(&before.parts).unwrap(),
        serde_json::to_value(&after.parts).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&before.hardware).unwrap(),
        serde_json::to_value(&after.hardware).unwrap()
    );
    assert!(layout::gaps(&next, "wall", 0, Length::ZERO, n("35")).is_empty());
    assert!(
        after
            .issues
            .iter()
            .any(|i| i.entity_id == o.id && i.severity == Severity::Provisional)
    );
    let mut actual = o.clone();
    actual.mount_height = n("34");
    actual.height = n("3");
    assert!(
        appliances::place(&p, "wall", &actual).is_err(),
        "A penetrating body must not bypass the base collision"
    );
}
#[test]
fn hood_and_range_share_horizontal_position_but_not_vertical_space_with_atomic_history() {
    let p = project();
    let range = appliances::preset(ApplianceKind::Range, &p.rooms[0].runs[0], 0, n("30"));
    let p = appliances::place(&p, "wall", &range).unwrap();
    let mut s = Session::new(p.clone());
    let hood = appliances::preset(ApplianceKind::RangeHood, &p.rooms[0].runs[0], 0, n("30"));
    let next = appliances::place(&p, "wall", &hood).unwrap();
    s.apply(s.preview_project(next)).unwrap();
    assert_eq!(s.project().rooms[0].runs[0].appliance_openings.len(), 2);
    let mut invalid = s.project().clone();
    invalid.rooms[0].runs[0].appliance_openings[1].mount_height = n("20");
    let accepted = s.project().clone();
    assert!(s.apply(s.preview_project(invalid)).is_err());
    assert_eq!(*s.project(), accepted);
    assert!(s.undo());
    assert_eq!(s.project().rooms[0].runs[0].appliance_openings.len(), 1);
    assert!(s.redo());
}
#[test]
fn exact_target_does_not_redirect_on_overlap_ceiling_or_a_changed_gap() {
    let p = project();
    let o = appliances::preset(ApplianceKind::Freezer, &p.rooms[0].runs[0], 0, n("0"));
    let gap = appliances::target(&p, "wall", &o).unwrap();
    let next = appliances::place(&p, "wall", &o).unwrap();
    assert!(layout::place_in_gap(&next, &gap, &layout::GapItem::opening(o.clone())).is_err());
    let mut another = o.clone();
    another.id = new_id("opening");
    assert!(appliances::place(&next, "wall", &another).is_err());
    another.offset = n("100");
    assert!(appliances::place(&p, "wall", &another).is_err());
    another.offset = n("60");
    another.mount_height = n("50");
    assert!(appliances::place(&p, "wall", &another).is_err());
    another.mount_height = Length::ZERO;
    another.row = 1;
    assert!(appliances::place(&p, "wall", &another).is_err());
}
#[test]
fn elevated_appliances_do_not_create_countertop_spans_and_artwork_is_shared() {
    for kind in [
        ApplianceKind::RangeHood,
        ApplianceKind::Cooktop,
        ApplianceKind::WallOven,
        ApplianceKind::Microwave,
        ApplianceKind::Freezer,
    ] {
        let p = project();
        let o = appliances::preset(kind, &p.rooms[0].runs[0], 0, n("0"));
        let p = appliances::place(&p, "wall", &o).unwrap();
        let d = engine::calculate(&p);
        let scene = drawing::elevation_scene(&p, &d, "wall", 0, None, true);
        assert!(!scene.shapes.iter().any(|s|matches!(s,drawing::Shape::Rect{label,..}if label.starts_with("Countertop preview"))),"{kind:?}");
        let encoded = serde_json::to_string(&scene).unwrap();
        assert!(encoded.contains(match kind {
            ApplianceKind::RangeHood => "Hood canopy",
            ApplianceKind::Cooktop => "Cooktop edge",
            ApplianceKind::WallOven => "Oven window",
            ApplianceKind::Microwave => "Microwave window",
            _ => "Freezer display",
        }));
    }
    let p = project();
    let mut raised = appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 0, n("0"));
    raised.mount_height = n("40");
    let p = appliances::place(&p, "wall", &raised).unwrap();
    let d = engine::calculate(&p);
    assert!(!drawing::elevation_scene(&p,&d,"wall",0,None,true).shapes.iter().any(|s|matches!(s,drawing::Shape::Rect{label,..}if label.starts_with("Countertop preview"))));
}
#[test]
fn v5_preserves_appliance_labels_and_geometry_and_v6_roundtrips_all_new_kinds() {
    let mut p = project();
    p.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    let mut old = appliances::preset(ApplianceKind::Other, &p.rooms[0].runs[0], 0, n("0"));
    old.name = "Freezer custom old label".into();
    old.mount_height = n("12");
    p.rooms[0].runs[0].appliance_openings.push(old.clone());
    let mut value = serde_json::to_value(&p).unwrap();
    value["format_version"] = 5.into();
    let loaded = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(loaded.format_version, 18);
    assert_eq!(loaded.rooms[0].runs[0].appliance_openings[0], old);
    value["rooms"][0]["runs"][0]["appliance_openings"][0]["kind"] = "freezer".into();
    assert!(persistence::parse_project(&value.to_string()).is_err());
    value["format_version"] = 6.into();
    assert!(persistence::parse_project(&value.to_string()).is_ok());
    for kind in ApplianceKind::ALL {
        let mut p = project();
        let opening = appliances::preset(kind, &p.rooms[0].runs[0], 0, n("0"));
        p.rooms[0].runs[0].appliance_openings.push(opening);
        assert_eq!(
            persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap(),
            p
        );
    }
}

#[test]
fn duplicate_keeps_exact_appliance_and_moves_full_reserves_with_fresh_identities() {
    let mut p = project();
    let mut o = appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 0, n("2"));
    o.id = "original".into();
    o.model = "DIY test dishwasher".into();
    o.service_zones.push(Zone {
        name: "Side access".into(),
        x: n("-2"),
        y: n("0"),
        z: n("0"),
        width: n("2"),
        depth: n("24"),
        height: n("34"),
    });
    o.enclosure_panels.push(EnclosurePanel {
        id: "original-panel".into(),
        side: Alignment::Left,
        material_id: p
            .materials
            .iter()
            .find(|m| m.thickness == n("3/4"))
            .unwrap()
            .id
            .clone(),
        height: n("34"),
        depth: n("24"),
        mount_height: n("0"),
        verified: true,
        source: "Measured side panel".into(),
    });
    p.rooms[0].runs[0].appliance_openings.push(o.clone());
    let mut session = Session::new(p.clone());
    let (preview, id) = session.preview_duplicate_appliance("original").unwrap();
    assert_eq!(*session.project(), p);
    session.apply(preview).unwrap();
    let copy = layout::appliance(session.project(), &id).unwrap().2;
    assert_eq!(copy.offset, n("28")); // original footprint 0..26, copy reserve 26..28, body 28..52
    assert_eq!(
        (copy.width, copy.height, copy.depth, copy.mount_height),
        (o.width, o.height, o.depth, o.mount_height)
    );
    assert_eq!(copy.service_zones, o.service_zones);
    assert_eq!(copy.model, o.model);
    assert_ne!(copy.enclosure_panels[0].id, o.enclosure_panels[0].id);
    assert!(!copy.enclosure_panels[0].verified);
    assert!(!copy.clearances_verified);
    assert_eq!(
        layout::appliance(session.project(), "original").unwrap().2,
        &o
    );
    assert!(session.undo());
    p.revision = session.project().revision;
    assert_eq!(*session.project(), p);
    assert!(session.redo());
    assert!(layout::appliance(session.project(), &id).is_some());
}

#[test]
fn appliance_duplicate_refuses_no_room_without_changing_source() {
    let mut p = project();
    p.rooms[0].runs[0].length = n("30");
    let mut o = appliances::preset(ApplianceKind::Range, &p.rooms[0].runs[0], 0, n("0"));
    o.id = "range".into();
    p.rooms[0].runs[0].appliance_openings.push(o);
    let session = Session::new(p.clone());
    assert!(
        session
            .preview_duplicate_appliance("range")
            .unwrap_err()
            .contains("No copy was added")
    );
    assert_eq!(*session.project(), p);
}

#[test]
fn refrigerator_duplicate_keeps_the_original_upper_link_and_selects_a_free_opening() {
    let mut p = project();
    let mut o = appliances::preset(ApplianceKind::Refrigerator, &p.rooms[0].runs[0], 0, n("0"));
    o.id = "fridge".into();
    p.rooms[0].runs[0].appliance_openings.push(o);
    let p = layout::add_fridge_upper(&p, "fridge").unwrap();
    let cabinets = p.rooms[0].runs[0].cabinets.clone();
    let mut s = Session::new(p);
    let (preview, id) = s.preview_duplicate_appliance("fridge").unwrap();
    s.apply(preview).unwrap();
    assert_eq!(s.project().rooms[0].runs[0].cabinets, cabinets);
    assert_eq!(
        layout::appliance(s.project(), &id).unwrap().2.offset,
        n("36")
    );
    assert_eq!(
        cabinets[0].above_appliance.as_ref().unwrap().opening_id,
        "fridge"
    );
}

#[test]
fn duplicate_hood_retains_mount_height_above_the_range_and_uses_a_new_gap() {
    let mut p = project();
    let mut o = appliances::preset(ApplianceKind::RangeHood, &p.rooms[0].runs[0], 0, n("0"));
    o.id = "hood".into();
    p.rooms[0].runs[0].appliance_openings.push(o);
    base(&mut p, "30", "30");
    let mut s = Session::new(p);
    let (preview, id) = s.preview_duplicate_appliance("hood").unwrap();
    s.apply(preview).unwrap();
    let copy = layout::appliance(s.project(), &id).unwrap().2;
    assert_eq!((copy.offset, copy.mount_height), (n("30"), n("66")));
}

#[test]
fn washer_and_dryer_keep_editable_geometry_installation_checks_and_v18_type() {
    for kind in [ApplianceKind::Washer, ApplianceKind::Dryer] {
        let p = project();
        let before = engine::calculate(&p);
        let mut o = appliances::preset(kind, &p.rooms[0].runs[0], 0, n("12"));
        assert_eq!(
            (o.width, o.height, o.depth, o.mount_height),
            (n("27"), n("39"), n("30"), n("0"))
        );
        o.name = format!("Laundry {}", kind.label());
        o.width = n("28");
        o.height = n("40");
        let next = appliances::place(&p, "wall", &o).unwrap();
        let d = engine::calculate(&next);
        assert_eq!(d.parts, before.parts);
        assert_eq!(d.hardware, before.hardware);
        assert!(
            d.issues
                .iter()
                .any(|i| i.entity_id == o.id && i.field == "appliance")
        );
        assert!(!o.supports_linked_upper());
        let scene = drawing::elevation_scene(&next, &d, "wall", 0, None, true);
        assert!(
            scene
                .shapes
                .iter()
                .any(|s| matches!(s,drawing::Shape::Rect{label,..}if label=="Laundry controls"))
        );
        assert!(!scene.shapes.iter().any(
            |s| matches!(s,drawing::Shape::Rect{label,..}if label.starts_with("Countertop preview"))
        ));
        let mut v = serde_json::to_value(&next).unwrap();
        v["format_version"] = 17.into();
        assert!(persistence::parse_project(&v.to_string()).is_err());
        assert_eq!(
            persistence::parse_project(&serde_json::to_string(&next).unwrap()).unwrap(),
            next
        );
        let mut s = Session::new(next);
        let (preview, id) = s.preview_duplicate_appliance(&o.id).unwrap();
        s.apply(preview).unwrap();
        assert_ne!(id, o.id);
        assert_eq!(layout::appliance(s.project(), &id).unwrap().2.kind, kind);
        assert!(s.undo());
        assert_eq!(s.project().rooms[0].runs[0].appliance_openings.len(), 1);
    }
}
