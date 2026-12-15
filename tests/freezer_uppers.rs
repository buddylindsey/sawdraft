use sawdraft::{
    appliances, application::Session, defaults, layout, measure::Length, model::*, persistence,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(kind: ApplianceKind) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Cold appliance wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("120");
    r.fitting_allowance = Length::ZERO;
    let mut o = appliances::preset(kind, &r, 0, n("24"));
    o.id = "appliance".into();
    o.width = n("30");
    o.height = n("72");
    r.appliance_openings.push(o);
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn upright_freezer_upper_follows_opening_gap_crown_and_survives_undo_and_reopen() {
    let p = fixture(ApplianceKind::Freezer);
    let mut s = Session::new(p.clone());
    let next = layout::add_fridge_upper(&p, "appliance").unwrap();
    let id = next.rooms[0].runs[0].cabinets[0].id.clone();
    s.apply(s.preview_project(next)).unwrap();
    let c = s.project().cabinet(&id).unwrap().2;
    assert_eq!(
        (c.offset, c.width, c.mount_height, c.height),
        (n("24"), n("30"), n("72"), n("36"))
    );
    assert!(layout::add_fridge_upper(s.project(), "appliance").is_err());
    assert!(s.undo());
    assert!(s.project().rooms[0].runs[0].cabinets.is_empty());
    assert!(s.redo());
    let mut next = s.project().clone();
    next.cabinet_mut(&id)
        .unwrap()
        .above_appliance
        .as_mut()
        .unwrap()
        .gap_above_opening = n("6");
    next.rooms[0].runs[0].appliance_openings[0].height = n("74");
    layout::update_linked_uppers(&mut next, "wall").unwrap();
    let c = next.cabinet(&id).unwrap().2;
    assert_eq!((c.mount_height, c.height), (n("80"), n("28")));
    let crown = CrownSpec::planning(CrownStyle::SquareStepped);
    let next = sawdraft::crown::configure(&next, &id, Some(crown)).unwrap();
    let c = next.cabinet(&id).unwrap().2;
    assert_eq!(c.mount_height, n("80"));
    assert_eq!(
        c.height,
        n("108") - n("80") - sawdraft::crown::height(c.crown.as_ref())
    );
    let text = serde_json::to_string(&next).unwrap();
    assert_eq!(persistence::parse_project(&text).unwrap(), next);
}
#[test]
fn fridge_still_works_and_other_appliances_and_reservations_cannot_take_a_linked_upper() {
    for kind in ApplianceKind::ALL {
        let p = fixture(kind);
        assert_eq!(
            layout::add_fridge_upper(&p, "appliance").is_ok(),
            matches!(kind, ApplianceKind::Refrigerator | ApplianceKind::Freezer),
            "{kind:?}"
        );
    }
    let mut p = fixture(ApplianceKind::Freezer);
    p.rooms[0].runs[0].appliance_openings[0].reserved_space = true;
    assert!(layout::add_fridge_upper(&p, "appliance").is_err());
}
#[test]
fn changing_a_linked_freezer_to_an_unsupported_appliance_is_rejected_atomically() {
    let p = fixture(ApplianceKind::Freezer);
    let mut p = layout::add_fridge_upper(&p, "appliance").unwrap();
    p.rooms[0].runs[0].appliance_openings[0].kind = ApplianceKind::Range;
    assert!(persistence::validate_references(&p).is_err());
    let before = p.clone();
    assert!(layout::update_linked_uppers(&mut p, "wall").is_err());
    assert_eq!(p, before);
}
