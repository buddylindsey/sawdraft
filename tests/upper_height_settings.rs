use sawdraft::{
    application::Session,
    crown, defaults, layout,
    model::*,
    persistence, planning, project_work,
    upper_layout::{self, TopHeightScope as Scope},
};
#[path = "support/upper_settings.rs"]
mod support;
use support::{add, fixture, height, n};
#[test]
fn fixed_heights_align_mixed_glass_wood_widths_and_inherit_for_future_cabinets() {
    let p = fixture();
    let laundry = height(&p, "laundry-a");
    let p = upper_layout::set_top_box_height(&p, "kitchen-b", Some(n(12)), Scope::Cabinet).unwrap();
    let p = upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(16)), Scope::Room).unwrap();
    assert_eq!(
        (height(&p, "kitchen-a"), height(&p, "kitchen-b")),
        (n(16), n(16))
    );
    assert_eq!(height(&p, "laundry-a"), laundry);
    assert_eq!(height(&p, "kitchen-other-wall"), n(16));
    assert!(
        upper_layout::small_top(&p, "kitchen-b")
            .unwrap()
            .top_box_height
            .is_none()
    );
    let p = add(&p, 0, "future", 24, DoorInfill::Glass);
    assert_eq!(height(&p, "future"), n(16));
    let p = upper_layout::set_top_box_height(&p, "laundry-a", Some(n(18)), Scope::Room).unwrap();
    let p = upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(14)), Scope::Project).unwrap();
    assert!(p.rooms.iter().all(|r| r.top_box_height.is_none()));
    for id in ["kitchen-a", "kitchen-b", "future", "laundry-a"] {
        assert_eq!(height(&p, id), n(14));
    }
    let p = upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(18)), Scope::Cabinet).unwrap();
    assert_eq!(height(&p, "kitchen-a"), n(18));
    assert_eq!(height(&p, "kitchen-b"), n(14));
    let p = upper_layout::set_top_box_height(&p, "kitchen-a", None, Scope::Cabinet).unwrap();
    assert_eq!(height(&p, "kitchen-a"), n(14));
    let p = planning::set_stack_width(&p, "kitchen-b", n(48)).unwrap();
    assert_eq!(height(&p, "kitchen-b"), n(14));
}
#[test]
fn fixed_top_height_and_crown_leave_exact_lower_remainders_at_8_and_9_feet() {
    let p = upper_layout::set_top_box_height(&fixture(), "kitchen-a", Some(n(16)), Scope::Project)
        .unwrap();
    for (id, lower_height, top_mount) in [("kitchen-a", 34, 88), ("laundry-a", 22, 76)] {
        let p =
            crown::configure(&p, id, Some(CrownSpec::planning(CrownStyle::SquareStepped))).unwrap();
        assert_eq!(height(&p, id), n(16));
        assert_eq!(p.cabinet(id).unwrap().2.height, n(lower_height));
        assert_eq!(
            upper_layout::small_top(&p, id).unwrap().mount_height,
            n(top_mount)
        );
        let mut resized = p.clone();
        let run_id = p.cabinet(id).unwrap().1.id.clone();
        upper_layout::resize_uppers(&mut resized, &run_id).unwrap();
        assert_eq!(resized, p);
        let s = Session::new(p.clone());
        assert_eq!(s.preview_project(p.clone()).project(), &p);
    }
}
#[test]
fn scoped_heights_are_atomic_with_locks_and_do_not_change_generic_equal_splits() {
    let mut p = fixture();
    p.cabinet_mut("laundry-a").unwrap().height_locked = true;
    let before = p.clone();
    assert!(
        upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(18)), Scope::Project).is_err()
    );
    assert_eq!(p, before);
    assert!(upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(4)), Scope::Room).is_err());
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Generic uppers", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Upper, "Split");
    c.width = n(30);
    c.height = n(54);
    c.mount_height = n(54);
    r.cabinets.push(c);
    let run = r.id.clone();
    p.rooms[0].runs.push(r);
    upper_layout::split_uppers(&mut p, &run).unwrap();
    let originals = p.rooms[0].runs[0].cabinets.clone();
    p.top_box_height = Some(n(16));
    let s = Session::new(p.clone());
    let prepared = s.preview_project(p);
    assert_eq!(prepared.project().rooms[0].runs[0].cabinets, originals);
}
#[test]
fn settings_undo_roundtrip_and_old_formats_keep_their_geometry_and_source_basis() {
    let p = fixture();
    let mut s = Session::new(p.clone());
    let next =
        upper_layout::set_top_box_height(&p, "kitchen-a", Some(n(16)), Scope::Project).unwrap();
    s.apply(s.preview_project(next)).unwrap();
    let saved = serde_json::to_string(s.project()).unwrap();
    assert_eq!(persistence::parse_project(&saved).unwrap(), *s.project());
    assert!(s.undo());
    assert_eq!(s.project().rooms, p.rooms);
    assert!(s.redo());
    assert_eq!(height(s.project(), "kitchen-b"), n(16));
    let top = upper_layout::small_top(s.project(), "kitchen-a").unwrap();
    let doc = persistence::cabinet_document(s.project(), &top.id).unwrap();
    assert_eq!(doc.cabinet.height, n(16));
    assert!(!doc.cabinet.square_top_doors);
    assert!(doc.cabinet.top_box_height.is_none());
    assert_eq!(
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
    let mut legacy = p.clone();
    legacy.format_version = 12;
    let basis = project_work::source_basis(&legacy);
    let parsed = persistence::parse_project(&serde_json::to_string(&legacy).unwrap()).unwrap();
    assert_eq!(parsed.rooms, legacy.rooms);
    assert_eq!(project_work::source_basis(&parsed), basis);
}
#[test]
fn fridge_extra_gap_is_separate_from_manufacturer_clearance_and_manual_box_height() {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Fridge", RunKind::Wall);
    r.id = "wall".into();
    r.ceiling_allowance = n(1);
    let mut o = sawdraft::appliances::preset(ApplianceKind::Refrigerator, &r, 0, n(0));
    o.id = "fridge".into();
    o.height = n(74);
    o.body_height = Some(n(72));
    o.clearance_top = Some(n(2));
    r.appliance_openings.push(o);
    p.rooms[0].runs.push(r);
    let p = layout::add_fridge_upper(&p, "fridge").unwrap();
    let id = p.rooms[0].runs[0].cabinets[0].id.clone();
    let p = crown::configure(
        &p,
        &id,
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    next.cabinet_mut(&id)
        .unwrap()
        .above_appliance
        .as_mut()
        .unwrap()
        .gap_above_opening = n(2);
    s.apply(s.preview_project(next)).unwrap();
    let c = s.project().cabinet(&id).unwrap().2;
    assert_eq!((c.mount_height, c.height), (n(76), n(27))); // 108 - 1 top allowance - 4 crown - (74 clear opening + 2 extra)
    let mut next = s.project().clone();
    let c = next.cabinet_mut(&id).unwrap();
    c.height = n(20);
    c.height_locked = true;
    c.above_appliance.as_mut().unwrap().auto_height = false;
    s.apply(s.preview_project(next)).unwrap();
    assert_eq!(s.project().cabinet(&id).unwrap().2.height, n(20));
    let accepted = s.project().clone();
    let mut bad = accepted.clone();
    bad.cabinet_mut(&id)
        .unwrap()
        .above_appliance
        .as_mut()
        .unwrap()
        .gap_above_opening = n(-1);
    assert!(s.apply(s.preview_project(bad)).is_err());
    assert_eq!(*s.project(), accepted);
    let mut bad = accepted.clone();
    bad.cabinet_mut(&id)
        .unwrap()
        .above_appliance
        .as_mut()
        .unwrap()
        .gap_above_opening = n(50);
    assert!(s.apply(s.preview_project(bad)).is_err());
    assert_eq!(*s.project(), accepted);
}
