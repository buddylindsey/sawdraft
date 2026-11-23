use cabinet_designer::{
    cutting, defaults, engine, estimate,
    layout::{self, GapItem},
    measure::Length,
    model::*,
    persistence,
};
fn fixture() -> Project {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Measured wall", RunKind::Wall);
    r.length = l("144");
    r.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Middle cabinet");
    c.offset = l("48");
    c.width = l("36");
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    p
}
fn opening(reserved: bool) -> ApplianceOpening {
    ApplianceOpening {
        id: new_id("opening"),
        name: if reserved {
            "Reserved empty space"
        } else {
            "Dishwasher"
        }
        .into(),
        kind: if reserved {
            ApplianceKind::Other
        } else {
            ApplianceKind::Dishwasher
        },
        row: 0,
        offset: l("84"),
        width: l("24"),
        depth: l("24"),
        mount_height: Length::ZERO,
        height: l("34"),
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
        reserved_space: reserved,
        service_zones: vec![],
        door_swing_zones: vec![],
        enclosure_panels: vec![],
    }
}
fn later_gap(p: &Project) -> layout::Gap {
    layout::gaps(p, &p.rooms[0].runs[0].id, 0, Length::ZERO, l("36"))[1].clone()
}
#[test]
fn selected_later_interval_wins_and_invalid_target_never_falls_back() {
    let p = fixture();
    let gap = later_gap(&p);
    let o = opening(false);
    let next = layout::place_in_gap(&p, &gap, &GapItem::opening(o.clone())).unwrap();
    assert_eq!(next.rooms[0].runs[0].appliance_openings[0].offset, l("84"));
    assert!(p.rooms[0].runs[0].appliance_openings.is_empty());
    assert_eq!(next.rooms[0].runs[0].cabinets, p.rooms[0].runs[0].cabinets);
    let mut oversized = o.clone();
    oversized.width = l("80");
    assert!(layout::place_in_gap(&p, &gap, &GapItem::opening(oversized)).is_err());
    let mut wrongplace = o.clone();
    wrongplace.offset = l("0");
    assert!(layout::place_in_gap(&p, &gap, &GapItem::opening(wrongplace)).is_err());
    assert!(
        layout::place_in_gap(&next, &gap, &GapItem::opening(o))
            .unwrap_err()
            .contains("changed")
    );
}
#[test]
fn actual_height_panels_and_row_constraints_are_checked() {
    let p = fixture();
    let gap = later_gap(&p);
    let mut c = Cabinet::preset(CabinetKind::Base, "Proposed");
    c.offset = l("84");
    c.width = l("60");
    c.surfaces.right = Surface::PlainPanel;
    assert!(layout::place_in_gap(&p, &gap, &GapItem::cabinet(c)).is_err());
    let mut wrong = opening(false);
    wrong.row = 1;
    assert!(layout::place_in_gap(&p, &gap, &GapItem::opening(wrong)).is_err());
    let mut p = p.clone();
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper");
    upper.offset = l("84");
    upper.width = l("36");
    upper.mount_height = l("54");
    p.rooms[0].runs[0].cabinets.push(upper);
    let gap = later_gap(&p);
    let mut fridge = opening(false);
    fridge.kind = ApplianceKind::Refrigerator;
    fridge.height = l("72");
    assert!(layout::place_in_gap(&p, &gap, &GapItem::opening(fridge)).is_err());
}
#[test]
fn plain_reservation_round_trips_without_parts_cost_or_manufacturer_tasks() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.clear();
    let gap = layout::gaps(&p, &p.rooms[0].runs[0].id, 0, Length::ZERO, l("36"))[0].clone();
    let mut o = opening(true);
    o.offset = l("48");
    let next = layout::place_in_gap(&p, &gap, &GapItem::opening(o.clone())).unwrap();
    let saved = serde_json::to_string(&next).unwrap();
    assert_eq!(persistence::parse_project(&saved).unwrap(), next);
    let d = engine::calculate(&next);
    assert!(d.parts.is_empty() && d.hardware.is_empty());
    assert!(!d.issues.iter().any(|i| i.entity_id == o.id));
    let cuts = cutting::optimize(&next, &d);
    let e = estimate::estimate(&next, &d, &cuts);
    assert_eq!(e.purchase_total_cents, Some(0));
    let mut old = next.clone();
    old.rooms[0].runs[0].appliance_openings[0].reserved_space = false;
    let raw = serde_json::to_string(&old).unwrap();
    assert!(!raw.contains("reserved_space"));
    let old = persistence::parse_project(&raw).unwrap();
    assert!(
        engine::calculate(&old)
            .issues
            .iter()
            .any(|i| i.entity_id == o.id && i.severity == Severity::Provisional)
    );
}
#[test]
fn imported_reservation_cannot_smuggle_purchased_parts_or_appliance_data() {
    let p = fixture();
    let gap = later_gap(&p);
    let mut o = opening(true);
    o.body_width = Some(l("20"));
    assert!(layout::place_in_gap(&p, &gap, &GapItem::opening(o)).is_err());
    let o = opening(true);
    let mut next = layout::place_in_gap(&p, &gap, &GapItem::opening(o)).unwrap();
    next.rooms[0].runs[0].appliance_openings[0]
        .enclosure_panels
        .push(EnclosurePanel {
            id: new_id("panel"),
            side: Alignment::Right,
            material_id: "ply34".into(),
            height: l("72"),
            depth: l("24"),
            mount_height: Length::ZERO,
            verified: true,
            source: "example".into(),
        });
    assert!(persistence::parse_project(&serde_json::to_string(&next).unwrap()).is_err());
    let d = engine::calculate(&next);
    assert!(!d.parts.iter().any(|p| p.role == "enclosure-panel"));
    assert!(
        d.issues
            .iter()
            .any(|i| i.severity == Severity::Error && i.message.contains("Plain reserved"))
    );
}
