use cabinet_designer::{
    appliances, application::Session, defaults, layout, measure::Length, model::*,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(cab_width: &str, app_width: &str, app_first: bool) -> Project {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Mixed run", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("144");
    r.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Drawers");
    c.id = "cab".into();
    c.width = n(cab_width);
    c.offset = if app_first {
        n(app_width)
    } else {
        Length::ZERO
    };
    let mut o = appliances::preset(
        ApplianceKind::Dishwasher,
        &r,
        0,
        if app_first {
            Length::ZERO
        } else {
            n(cab_width)
        },
    );
    o.id = "dw".into();
    o.width = n(app_width);
    r.cabinets.push(c);
    r.appliance_openings.push(o);
    let mut other = Cabinet::preset(CabinetKind::Base, "Unchanged");
    other.id = "outside".into();
    other.offset = n("108");
    other.width = n("30");
    r.cabinets.push(other);
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Unchanged upper");
    upper.id = "upper".into();
    upper.width = n("36");
    upper.height = n("30");
    upper.mount_height = n("78");
    r.cabinets.push(upper);
    p.rooms[0].runs = vec![r];
    layout::materialize_platforms(&mut p);
    p
}
#[test]
fn equal_and_unequal_swaps_work_from_either_item_in_both_directions_and_preserve_identity_history()
{
    for (cw, aw) in [("24", "24"), ("36", "24"), ("24", "36")] {
        for first in [false, true] {
            for id in ["dw", "cab"] {
                let p = fixture(cw, aw, first);
                let before = p.clone();
                let c = p.cabinet("cab").unwrap().2.clone();
                let o = layout::appliance(&p, "dw").unwrap().2.clone();
                let (moving_offset, moving_width, other_offset, other_width) = if id == "dw" {
                    (o.offset, o.width, c.offset, c.width)
                } else {
                    (c.offset, c.width, o.offset, o.width)
                };
                let pointer = other_offset + other_width / 2 - moving_width / 2;
                assert_ne!(pointer, moving_offset);
                let next = layout::move_or_reorder_item(&p, id, pointer)
                    .unwrap_or_else(|e| panic!("{cw}/{aw}/{first}/{id} at {pointer}: {e}"));
                assert_eq!(p, before);
                let mut expected_c = c.clone();
                expected_c.offset = if first { Length::ZERO } else { n(aw) };
                let mut expected_o = o;
                expected_o.offset = if first { n(cw) } else { Length::ZERO };
                assert_eq!(next.cabinet("cab").unwrap().2, &expected_c);
                assert_eq!(layout::appliance(&next, "dw").unwrap().2, &expected_o);
                assert_eq!(
                    next.cabinet("outside").unwrap().2,
                    p.cabinet("outside").unwrap().2
                );
                assert_eq!(
                    next.cabinet("upper").unwrap().2,
                    p.cabinet("upper").unwrap().2
                );
                let old = p.rooms[0].runs[0]
                    .platform_spans
                    .as_ref()
                    .unwrap()
                    .iter()
                    .find(|s| s.members == ["cab"])
                    .unwrap();
                let new = next.rooms[0].runs[0]
                    .platform_spans
                    .as_ref()
                    .unwrap()
                    .iter()
                    .find(|s| s.members == ["cab"])
                    .unwrap();
                let mut expected = old.clone();
                expected.offset = expected.offset + expected_c.offset - c.offset;
                assert_eq!(new, &expected);
                let mut s = Session::new(p.clone());
                s.apply(s.preview_project(next)).unwrap();
                assert!(s.undo());
                assert_eq!(s.project().rooms, p.rooms);
                assert!(s.redo());
                assert_eq!(
                    s.project().cabinet("cab").unwrap().2.offset,
                    expected_c.offset
                );
            }
        }
    }
}
#[test]
fn panel_thickness_and_real_gaps_are_kept_in_swap_packing() {
    let mut p = fixture("30", "24", true);
    let o = &mut p.rooms[0].runs[0].appliance_openings[0];
    o.enclosure_panels.push(EnclosurePanel {
        id: "panel".into(),
        side: Alignment::Right,
        material_id: "ply34".into(),
        height: n("34"),
        depth: n("24"),
        mount_height: Length::ZERO,
        verified: true,
        source: "Test geometry only".into(),
    });
    p.cabinet_mut("cab").unwrap().offset = n("24 3/4");
    p.rooms[0].runs[0].platform_spans = None;
    layout::materialize_platforms(&mut p);
    let next = layout::move_or_reorder_item(&p, "dw", n("30")).unwrap();
    assert_eq!(next.cabinet("cab").unwrap().2.offset, Length::ZERO);
    assert_eq!(layout::appliance(&next, "dw").unwrap().2.offset, n("30"));
    assert_eq!(
        layout::appliance(&next, "dw").unwrap().2.enclosure_panels,
        layout::appliance(&p, "dw").unwrap().2.enclosure_panels
    );
    // Preserve a deliberate three-inch gap when changing order.
    let mut p = fixture("36", "24", true);
    p.cabinet_mut("cab").unwrap().offset = n("27");
    p.rooms[0].runs[0].platform_spans = None;
    layout::materialize_platforms(&mut p);
    let next = layout::move_or_reorder_item(&p, "dw", n("39")).unwrap();
    assert_eq!(layout::appliance(&next, "dw").unwrap().2.offset, n("39"));
    assert_eq!(next.cabinet("cab").unwrap().2.offset, Length::ZERO);
}
#[test]
fn fixed_reservations_locks_and_linked_fridges_are_not_displaced() {
    let mut locked = fixture("36", "24", true);
    locked.cabinet_mut("cab").unwrap().position_locked = true;
    assert!(layout::move_or_reorder_item(&locked, "dw", n("36")).is_err());
    let mut reserved = fixture("36", "24", true);
    let o = &mut reserved.rooms[0].runs[0].appliance_openings[0];
    o.kind = ApplianceKind::Other;
    o.reserved_space = true;
    assert!(layout::move_or_reorder_item(&reserved, "cab", Length::ZERO).is_err());
    assert!(layout::move_or_reorder_item(&reserved, "dw", n("72")).is_err());
    let mut fridge = fixture("36", "24", true);
    fridge.rooms[0].runs[0].cabinets.retain(|c| c.id != "upper");
    let o = &mut fridge.rooms[0].runs[0].appliance_openings[0];
    o.kind = ApplianceKind::Refrigerator;
    o.height = n("72");
    let fridge = layout::add_fridge_upper(&fridge, "dw").unwrap();
    assert!(layout::move_or_reorder_item(&fridge, "dw", n("72")).is_err());
    assert!(layout::move_or_reorder_item(&fridge, "cab", Length::ZERO).is_err());
    let mut grouped = fixture("36", "24", true);
    grouped.cabinet_mut("cab").unwrap().stack_group = Some("group".into());
    assert!(layout::move_or_reorder_item(&grouped, "dw", n("36")).is_err());
}
#[test]
fn operating_reserves_and_service_zones_must_fit_after_a_swap() {
    let mut p = fixture("36", "24", true);
    p.rooms[0].runs[0].appliance_openings[0]
        .service_zones
        .push(Zone {
            name: "Left service reserve".into(),
            x: n("-6"),
            y: Length::ZERO,
            z: Length::ZERO,
            width: n("6"),
            depth: n("24"),
            height: n("34"),
        });
    // Initially it is outside the cabinet; after moving right it would collide without new space.
    let before = p.clone();
    assert!(layout::move_or_reorder_item(&p, "dw", n("36")).is_err());
    assert_eq!(p, before);
    let mut p = fixture("36", "24", true);
    p.operating_clearances.push(OperatingClearance {
        id: "reserve".into(),
        cabinet_id: "cab".into(),
        side: ClearanceSide::Right,
        adjacent_object_id: None,
        reserved_width: n("3"),
        required_gap: Length::ZERO,
        opening_degrees: None,
        pull_projection: Length::ZERO,
        source: String::new(),
        applicability: String::new(),
        site_condition: String::new(),
        verified_input_basis: None,
    });
    assert!(layout::move_or_reorder_item(&p, "dw", n("36")).is_err());
}
#[test]
fn changed_appliance_cannot_keep_an_old_error_and_elevated_units_only_free_move() {
    let mut p = fixture("36", "24", true);
    p.rooms[0].runs[0].appliance_openings[0].height = n("120");
    let before = p.clone();
    assert!(layout::move_or_reorder_item(&p, "dw", n("72")).is_err());
    assert_eq!(p, before);
    let mut p = fixture("36", "24", true);
    let o = &mut p.rooms[0].runs[0].appliance_openings[0];
    o.kind = ApplianceKind::Microwave;
    o.mount_height = n("54");
    o.height = n("17");
    let next = layout::move_or_reorder_item(&p, "dw", n("72")).unwrap();
    assert_eq!(next.cabinet("cab").unwrap().2, p.cabinet("cab").unwrap().2);
    assert_eq!(layout::appliance(&next, "dw").unwrap().2.offset, n("72"));
}
#[test]
fn wall_openings_and_other_rows_are_not_repacked_or_crossed() {
    let mut p = fixture("24", "24", false);
    p.rooms[0].runs[0].cabinets.retain(|c| c.id != "upper");
    p.rooms[0].runs[0].appliance_openings[0].offset = n("60");
    p = layout::add_wall_opening(
        &p,
        "wall",
        0,
        ObstacleKind::PassThrough,
        "Pantry",
        n("24"),
        n("36"),
        n("80"),
        Length::ZERO,
    )
    .unwrap();
    assert!(layout::move_or_reorder_item(&p, "dw", Length::ZERO).is_err());
    let mut p = fixture("36", "24", true);
    p.rooms[0].runs[0].kind = RunKind::Island;
    let mut other = p.cabinet("outside").unwrap().2.clone();
    other.id = "opposite".into();
    other.row = 1;
    other.offset = Length::ZERO;
    p.rooms[0].runs[0].cabinets.push(other.clone());
    let mut back = appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 1, n("30"));
    back.id = "back-dishwasher".into();
    back.width = n("30");
    p.rooms[0].runs[0].appliance_openings.push(back.clone());
    let next = layout::move_or_reorder_item(&p, "dw", n("36")).unwrap();
    assert_eq!(next.cabinet("opposite").unwrap().2, &other);
    assert_eq!(
        layout::appliance(&next, "back-dishwasher").unwrap().2,
        &back
    );
}

#[test]
fn moving_an_already_overlapping_appliance_cannot_preserve_a_cabinet_or_appliance_owned_error() {
    let mut p = fixture("36", "24", true);
    p.rooms[0].runs[0].appliance_openings[0].width = n("30");
    let before = p.clone();
    assert!(layout::move_or_reorder_item(&p, "dw", n("1")).is_err());
    assert_eq!(p, before);
    let mut p = fixture("36", "24", true);
    p.rooms[0].runs[0].cabinets.clear();
    p.rooms[0].runs[0].platform_spans = None;
    let mut second = appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 0, n("20"));
    second.id = "second".into();
    p.rooms[0].runs[0].appliance_openings.push(second);
    assert!(layout::move_or_reorder_item(&p, "second", n("21")).is_err());
    assert!(
        layout::move_or_reorder_item(&p, "second", n("60")).is_ok(),
        "A move that actually resolves overlap remains available"
    );
}
