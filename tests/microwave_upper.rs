use sawdraft::{
    application::Session, defaults, engine, measure::Length, model::*, persistence, planning,
    upper_layout,
};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> (Project, String) {
    let mut p = defaults::legacy_project();
    p.profiles[0].frame_width = l("1 1/2");
    let mut run = Run::new("Microwave wall", RunKind::Wall);
    run.length = l("120");
    let mut c = Cabinet::preset(CabinetKind::Upper, "Microwave upper");
    c.profile_id = p.profiles[0].id.clone();
    c.width = l("30");
    c.height = l("36");
    c.mount_height = l("54");
    planning::microwave_upper(&mut c, l("1 1/2"));
    let id = c.id.clone();
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    (p, id)
}
#[test]
fn upper_opening_has_real_divider_and_survives_edit_history_and_file_roundtrip() {
    let (p, id) = fixture();
    let mut s = Session::new(p);
    let before = s.project().cabinet(&id).unwrap().2.clone();
    let d = engine::calculate(s.project());
    let aperture = d
        .openings
        .iter()
        .find(|o| o.front_id == before.sections[0].fronts[1].id)
        .unwrap();
    assert_eq!(
        (aperture.width, aperture.height, aperture.z),
        (l("27"), l("17"), l("1 1/2"))
    );
    let top = d
        .openings
        .iter()
        .find(|o| o.front_id == before.sections[0].fronts[0].id)
        .unwrap();
    assert_eq!(top.height, l("14 1/2"));
    let shelf = d
        .parts
        .iter()
        .find(|p| p.id.contains(&before.sections[0].shelves[0].id))
        .unwrap();
    assert_eq!(shelf.origin[2], l("18 1/2"));
    assert_eq!(shelf.quantity, 1);
    assert!(
        !d.issues.iter().any(|i| i.severity == Severity::Error),
        "{:?}",
        d.issues
    );
    assert!(s.project().rooms[0].runs[0].appliance_openings.is_empty());
    let mut next = s.project().clone();
    assert!(planning::set_lower_open_compartment(
        next.cabinet_mut(&id).unwrap(),
        l("1 1/2"),
        l("19")
    ));
    s.apply(s.preview_project(next)).unwrap();
    let changed = s.project().cabinet(&id).unwrap().2.clone();
    assert_eq!(changed.sections[0].shelves[0].elevation, l("20 1/2"));
    assert_eq!(
        changed.sections[0].shelves[0].id,
        before.sections[0].shelves[0].id
    );
    assert_eq!(
        changed.sections[0].fronts[1].id,
        before.sections[0].fronts[1].id
    );
    assert!(s.undo());
    assert_eq!(s.project().cabinet(&id).unwrap().2, &before);
    assert!(s.redo());
    assert_eq!(s.project().cabinet(&id).unwrap().2, &changed);
    let restored =
        persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(restored, *s.project());
    let mut invalid = restored.clone();
    planning::set_lower_open_compartment(invalid.cabinet_mut(&id).unwrap(), l("1 1/2"), l("40"));
    assert!(s.apply(s.preview_project(invalid)).is_err());
    assert_eq!(s.project(), &restored);
}
#[test]
fn automatic_upper_sizing_keeps_the_fixed_opening_and_ambiguous_layouts_are_not_guessed() {
    let (mut p, id) = fixture();
    p.cabinet_mut(&id).unwrap().height_locked = false;
    let run = p.rooms[0].runs[0].id.clone();
    upper_layout::resize_uppers(&mut p, &run).unwrap();
    let c = p.cabinet(&id).unwrap().2;
    assert_eq!(c.height, l("54"));
    assert_eq!(c.sections[0].shelves[0].elevation, l("18 1/2"));
    assert_eq!(
        planning::lower_open_compartment(c, l("1 1/2")).unwrap().0,
        l("17")
    );
    let mut custom = c.clone();
    let duplicate = custom.sections[0].shelves[0].clone();
    custom.sections[0].shelves.push(duplicate);
    assert!(planning::lower_open_compartment(&custom, l("1 1/2")).is_none());
}

#[test]
fn ceiling_edit_through_session_preserves_clear_opening_and_divider() {
    let (mut p, id) = fixture();
    p.cabinet_mut(&id).unwrap().height_locked = false;
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    next.rooms[0].ceiling = l("96");
    session.apply(session.preview_project(next)).unwrap();
    let c = session.project().cabinet(&id).unwrap().2;
    assert_eq!(c.height, l("42"));
    assert_eq!(c.sections[0].shelves[0].elevation, l("18 1/2"));
    let design = engine::calculate(session.project());
    let opening = design
        .openings
        .iter()
        .find(|o| o.front_id == c.sections[0].fronts[1].id)
        .unwrap();
    assert_eq!((opening.z, opening.height), (l("1 1/2"), l("17")));
}
