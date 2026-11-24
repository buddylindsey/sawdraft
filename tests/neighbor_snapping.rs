use cabinet_designer::{appliances, defaults, layout, measure::Length, model::*};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Snap wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("120");
    r.fitting_allowance = Length::ZERO;
    for (id, x, w) in [("neighbor", "0", "30"), ("moving", "72", "24")] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.offset = n(x);
        c.width = n(w);
        r.cabinets.push(c);
    }
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn nearby_installed_edges_attract_from_either_side_and_outside_the_range_stays_free() {
    let p = fixture();
    let before = p.clone();
    for candidate in [n("28 1/2"), n("31 1/2")] {
        let (offset, guide) = layout::snap_offset(&p, "moving", candidate, n("2"));
        assert_eq!(offset, n("30"));
        assert_eq!(guide.as_deref(), Some("Snapped to neighboring edge"));
        let next = layout::move_or_reorder_item(&p, "moving", offset).unwrap();
        assert_eq!(next.cabinet("moving").unwrap().2.offset, n("30"));
    }
    assert_eq!(
        layout::snap_offset(&p, "moving", n("33"), n("2")),
        (n("33"), None)
    );
    assert_eq!(p, before);
}
#[test]
fn appliance_edges_include_enclosure_thickness_and_service_reserves() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.retain(|c| c.id == "moving");
    let r = &mut p.rooms[0].runs[0];
    let mut o = appliances::preset(ApplianceKind::Dishwasher, r, 0, Length::ZERO);
    o.id = "dw".into();
    o.enclosure_panels.push(EnclosurePanel {
        id: "panel".into(),
        side: Alignment::Right,
        material_id: "ply34".into(),
        height: n("34"),
        depth: n("24"),
        mount_height: Length::ZERO,
        verified: false,
        source: String::new(),
    });
    o.service_zones.push(Zone {
        name: "Side access".into(),
        x: n("24"),
        y: Length::ZERO,
        z: Length::ZERO,
        width: n("3"),
        depth: n("24"),
        height: n("34"),
    });
    r.appliance_openings.push(o);
    let (offset, _) = layout::snap_offset(&p, "moving", n("28"), n("2"));
    assert_eq!(offset, n("27"));
    assert!(layout::move_or_reorder_item(&p, "moving", offset).is_ok());
    // Moving the appliance uses its full reserve as well: right reserve at +27 meets cabinet at72.
    let (offset, _) = layout::snap_offset(&p, "dw", n("44"), n("2"));
    assert_eq!(offset, n("45"));
    assert!(layout::move_or_reorder_item(&p, "dw", offset).is_ok());
}
#[test]
fn opposite_faces_locks_and_invalid_targets_do_not_create_false_attraction() {
    let mut p = fixture();
    p.rooms[0].runs[0].kind = RunKind::Island;
    p.cabinet_mut("neighbor").unwrap().row = 1;
    assert_eq!(
        layout::snap_offset(&p, "moving", n("31"), n("2")),
        (n("31"), None)
    );
    p.cabinet_mut("moving").unwrap().position_locked = true;
    assert_eq!(
        layout::snap_offset(&p, "moving", n("31"), n("2")).0,
        n("72")
    );
    let mut p = fixture();
    p = layout::add_wall_opening(
        &p,
        "wall",
        0,
        ObstacleKind::PassThrough,
        "Passage",
        n("30"),
        n("30"),
        n("80"),
        Length::ZERO,
    )
    .unwrap();
    assert_eq!(
        layout::snap_offset(&p, "moving", n("31"), n("2")),
        (n("31"), None)
    );
}
