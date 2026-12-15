use sawdraft::{
    application::Session,
    defaults, drawing, engine,
    full_height::{self, Options},
    layout,
    measure::Length,
    model::*,
    persistence,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> (Project, layout::Gap) {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("180");
    r.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![r];
    let gap = layout::gaps(&p, "wall", 0, Length::ZERO, n("35"))[0].clone();
    (p, gap)
}
#[test]
fn separate_boxes_use_worked_front_math_and_one_kick_plate_and_roundtrip() {
    let (p, gap) = fixture();
    let (p, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let (_, r, g, root) = full_height::group(&p, &id).unwrap();
    let ids = &g.columns[0].modules;
    assert_eq!(root.height, n("31")); // 3*8 + 4*1.5 - 6*.5 + 4 kick plate
    assert_eq!(p.cabinet(&ids[1]).unwrap().2.height, n("38 1/2"));
    assert_eq!(p.cabinet(&ids[1]).unwrap().2.mount_height, n("31"));
    assert_eq!(p.cabinet(&ids[2]).unwrap().2.mount_height, n("69 1/2"));
    assert_eq!(
        r.platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .filter(|s| s.platform.enabled)
            .count(),
        1
    );
    let d = engine::calculate(&p);
    assert_eq!(d.assemblies.len(), 3);
    assert_eq!(
        d.parts.iter().filter(|p| p.role == "case-bottom").count(),
        3
    );
    assert_eq!(d.parts.iter().filter(|p| p.role == "case-side").count(), 6);
    assert_eq!(
        d.openings
            .iter()
            .filter(|o| o.cabinet_id == id)
            .map(|o| o.front_height)
            .collect::<Vec<_>>(),
        vec![n("8"); 3]
    );
    assert!(
        !d.issues.iter().any(|i| i.severity == Severity::Error),
        "{:?}",
        d.issues
    );
    assert!(!drawing::elevation_scene(&p,&d,"wall",0,None,true).shapes.iter().any(|s|matches!(s,drawing::Shape::Rect{label,..}if label.starts_with("Countertop preview"))));
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    let doc = persistence::cabinet_document(&p, &id).unwrap();
    assert!(doc.cabinet.notes.contains("one physical box"));
    assert_eq!(
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
}
#[test]
fn counts_individual_heights_ceiling_and_crown_preserve_surviving_identities() {
    let (p, gap) = fixture();
    let (p, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let ids = full_height::group(&p, &id).unwrap().2.columns[0]
        .modules
        .clone();
    let fronts = p.cabinet(&id).unwrap().2.sections[0].fronts.clone();
    let p = full_height::configure(&p, &ids[1], 4, 3, n("8")).unwrap();
    assert_eq!(
        full_height::group(&p, &id).unwrap().2.columns[0].modules[..3],
        ids
    );
    assert_eq!(p.cabinet(&id).unwrap().2.sections[0].fronts[..3], fronts);
    assert_eq!(p.cabinet(&id).unwrap().2.height, n("39 1/2"));
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[0].height = Some(n("6"));
    session.apply(session.preview_project(next)).unwrap();
    assert_eq!(
        session.project().cabinet(&id).unwrap().2.height,
        n("37 1/2")
    );
    let mut next = session.project().clone();
    next.rooms[0].ceiling = n("96");
    session.apply(session.preview_project(next)).unwrap();
    let (_, _, g, root) = full_height::group(session.project(), &id).unwrap();
    assert_eq!(g.height, n("96"));
    assert_eq!(root.height, n("37 1/2"));
    let p = sawdraft::crown::configure(
        session.project(),
        &id,
        Some(CrownSpec::planning(CrownStyle::AngledShaker)),
    )
    .unwrap();
    let (_, r, g, _) = full_height::group(&p, &id).unwrap();
    let top = r
        .cabinets
        .iter()
        .find(|c| Some(&c.id) == g.columns[0].modules.last())
        .unwrap();
    assert_eq!(top.mount_height + top.height, n("92"));
    let before = p.clone();
    assert!(full_height::configure(&p, &id, 12, 3, n("20")).is_err());
    assert_eq!(p, before);
    let p = full_height::configure(&p, &id, 2, 1, n("8")).unwrap();
    assert_eq!(
        full_height::group(&p, &id).unwrap().2.columns[0].modules,
        ids[..2]
    );
    assert_eq!(p.cabinet(&id).unwrap().2.sections[0].fronts.len(), 2);
}
#[test]
fn group_move_duplicate_delete_and_undo_are_atomic_and_keep_other_cabinets() {
    let (p, gap) = fixture();
    let (mut p, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let top = full_height::group(&p, &id).unwrap().2.columns[0].modules[2].clone();
    p = layout::move_or_reorder_item(&p, &top, n("12")).unwrap();
    assert!(
        p.rooms[0].runs[0]
            .cabinets
            .iter()
            .all(|c| c.offset == n("12"))
    );
    let (p, copy) = full_height::duplicate(&p, &id).unwrap();
    assert_ne!(id, copy);
    assert_eq!(p.rooms[0].runs[0].built_ins.len(), 2);
    persistence::validate_references(&p).unwrap();
    let mut session = Session::new(p.clone());
    let next = layout::delete_cabinet(&p, &top).unwrap();
    session.apply(session.preview_project(next)).unwrap();
    assert!(session.project().cabinet(&id).is_none());
    assert!(session.project().cabinet(&copy).is_some());
    assert!(session.undo());
    assert_eq!(session.project().rooms, p.rooms);
    let before = session.project().clone();
    assert!(layout::move_or_reorder_item(&before, &id, n("170")).is_err());
    assert_eq!(*session.project(), before);
}
#[test]
fn smaller_count_retains_started_part_review_and_preserves_shelves_and_locks() {
    let (p, gap) = fixture();
    let (mut p, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let ids = full_height::group(&p, &id).unwrap().2.columns[0]
        .modules
        .clone();
    let upper = p.cabinet_mut(&ids[1]).unwrap();
    upper.height_locked = true;
    upper.height = n("32");
    upper.sections[0].shelves.push(Shelf {
        id: "kept-shelf".into(),
        kind: ShelfKind::Adjustable,
        elevation: n("16"),
        depth: n("20"),
    });
    let mut session = Session::new(p);
    let p = full_height::configure(session.project(), &id, 3, 3, n("8")).unwrap();
    session.apply(session.preview_project(p)).unwrap();
    assert_eq!(
        session.project().cabinet(&ids[1]).unwrap().2.height,
        n("32")
    );
    assert_eq!(
        session.project().cabinet(&ids[1]).unwrap().2.sections[0].shelves[0].id,
        "kept-shelf"
    );
    let gone = full_height::group(session.project(), &id)
        .unwrap()
        .2
        .columns[0]
        .modules
        .last()
        .unwrap()
        .clone();
    let mut verified = session.project().clone();
    verified.rooms[0].runs[0].built_ins[0].construction_verified = true;
    verified.rooms[0].runs[0].built_ins[0].source = "Test fixture stack method".into();
    session.apply(session.preview_project(verified)).unwrap();
    let part = session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == gone && p.ready)
        .unwrap()
        .id
        .clone();
    session.mark_progress(&part, BuildState::Cut).unwrap();
    let next = full_height::configure(session.project(), &id, 3, 2, n("8")).unwrap();
    let preview = session.preview_project(next);
    assert!(
        preview
            .impacts()
            .iter()
            .any(|i| i.part_id == part && i.after.is_none())
    );
}
#[test]
fn older_project_schema_is_frozen_and_bad_shapes_or_widths_do_not_mutate_input() {
    let (p, gap) = fixture();
    let mut v = serde_json::to_value(&p).unwrap();
    v["format_version"] = 16.into();
    assert_eq!(
        persistence::parse_project(&v.to_string()).unwrap().rooms,
        p.rooms
    );
    let (next, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let mut v = serde_json::to_value(&next).unwrap();
    v["format_version"] = 16.into();
    assert!(persistence::parse_project(&v.to_string()).is_err());
    let mut invalid = next.clone();
    invalid.rooms[0].runs[0].built_ins[0].columns.clear();
    assert!(persistence::validate_references(&invalid).is_err());
    assert!(
        full_height::add(
            &p,
            &gap,
            &Options {
                width: n("190"),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(full_height::configure(&next, &id, 0, 2, n("8")).is_err());
    assert!(
        full_height::add(
            &p,
            &gap,
            &Options {
                width: n("9"),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(p.rooms[0].runs[0].cabinets.is_empty());
}

#[test]
fn managed_door_boxes_reject_multiple_fronts_and_default_hinges_follow_box_count() {
    let (p, gap) = fixture();
    let (p, id) = full_height::add(&p, &gap, &Options::default()).unwrap();
    let p = full_height::configure(&p, &id, 1, 1, n("6")).unwrap();
    let upper = full_height::group(&p, &id).unwrap().2.columns[0].modules[1].clone();
    assert!(p.cabinet(&upper).unwrap().2.sections[0].fronts[0].hinges_per_door >= 3);
    let p = full_height::configure(&p, &id, 1, 8, n("6")).unwrap();
    let c = p.cabinet(&upper).unwrap().2;
    assert_eq!(c.sections[0].fronts[0].hinges_per_door, 2);
    assert!(
        !engine::calculate(&p)
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error)
    );
    let mut invalid = p.clone();
    invalid.cabinet_mut(&upper).unwrap().sections[0]
        .fronts
        .push(Front::new(FrontKind::DoorPair));
    assert!(persistence::validate_references(&invalid).is_err());
}
