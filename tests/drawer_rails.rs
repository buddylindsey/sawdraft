use sawdraft::{
    application::Session,
    defaults,
    drawing::{self, Shape, View},
    engine,
    measure::Length,
    model::*,
    persistence,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(height: &str) -> (Project, String, String) {
    let mut p = defaults::legacy_project();
    // Match the proportion comparison, independently of the existing house profile.
    p.profiles[0].front_frame_width = n("2 1/4");
    let mut run = Run::new("Drawer rail test", RunKind::Wall);
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Drawer above doors");
    c.width = n("26"); // 24-inch visible front with this face frame / overlay
    c.sections[0].fronts = vec![
        Front::new(FrontKind::Drawer),
        Front::new(FrontKind::DoorPair),
    ];
    c.sections[0].fronts[0].height = Some(n(height));
    let ids = (c.id.clone(), c.sections[0].fronts[0].id.clone());
    run.cabinets.push(c);
    p.rooms[0].runs.push(run);
    (p, ids.0, ids.1)
}
fn front_part<'a>(d: &'a Design, front: &str, suffix: &str) -> &'a Part {
    d.parts
        .iter()
        .find(|p| p.id.contains(front) && p.id.ends_with(suffix))
        .unwrap()
}
#[test]
fn automatic_drawer_rails_use_visible_height_and_exact_measured_parts() {
    for (height, rail, exposed) in [
        ("6", "1 1/2", "3"),
        ("7", "1 3/4", "3 1/2"),
        ("8", "2", "4"),
        ("9", "2 1/4", "4 1/2"),
        ("12", "2 1/4", "7 1/2"),
    ] {
        let (p, _, front) = fixture(height);
        let s = Session::new(p);
        let d = s.design();
        let bottom = front_part(d, &front, "rail-bottom");
        let top = front_part(d, &front, "rail-top");
        let panel = front_part(d, &front, "panel");
        // Existing profile has 3/4-inch engagement; the exposed center excludes it.
        assert_eq!(bottom.finished_width, n(rail));
        assert_eq!(top.finished_width, n(rail));
        assert_eq!(bottom.finished_length, n("21")); // 24 - 2*2.25 + 2*.75
        assert_eq!(panel.finished_width, n("21"));
        assert_eq!(panel.finished_length, n(exposed) + n("1 1/2"));
        assert_eq!(top.origin[2] - bottom.origin[2], n(height) - n(rail));
        assert_eq!(
            front_part(d, &front, "stile-left").finished_width,
            n("2 1/4")
        );
        assert!(bottom.ready);
    }
    // Opening-locked and auto fronts must use resolved visible height, not Front.height.
    let (mut p, id, front) = fixture("6");
    let f = &mut p.cabinet_mut(&id).unwrap().sections[0].fronts[0];
    f.height = None;
    f.opening_height = Some(n("5"));
    let s = Session::new(p);
    assert_eq!(
        front_part(s.design(), &front, "rail-top").finished_width,
        n("1 1/2")
    );
}
#[test]
fn rail_override_round_trips_and_does_not_resize_other_construction() {
    let (p, id, front) = fixture("6");
    let mut s = Session::new(p);
    let before = s.design().parts.clone();
    let mut next = s.project().clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[0].drawer_rail_width = Some(n("2"));
    s.apply(s.preview_project(next)).unwrap();
    for part in &before {
        if !part.id.contains(&front) || part.role != "front-rail" && part.role != "front-panel" {
            assert_eq!(
                s.design().parts.iter().find(|p| p.id == part.id).unwrap(),
                part
            );
        }
    }
    assert_eq!(
        front_part(s.design(), &front, "rail-top").finished_width,
        n("2")
    );
    let loaded = persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(&loaded, s.project());
    let doc = persistence::cabinet_document(&loaded, &id).unwrap();
    assert_eq!(
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
    assert_eq!(
        doc.profiles[0].drawer_rail_default,
        DrawerRailDefault::HeightAware
    );
    let mut destination = defaults::legacy_project();
    let room_id = destination.rooms[0].id.clone();
    let run = Run::new("Imported drawers", RunKind::Wall);
    let run_id = run.id.clone();
    destination.rooms[0].runs.push(run);
    let mut imported = Session::new(destination);
    let preview = imported
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room_id, &run_id)
        .unwrap();
    imported.apply(preview).unwrap();
    let c = &imported.project().rooms[0].runs[0].cabinets[0];
    assert_ne!(c.id, id);
    assert_eq!(
        imported.project().profile(c).unwrap().drawer_rail_default,
        DrawerRailDefault::HeightAware
    );
    assert_eq!(c.sections[0].fronts[0].drawer_rail_width, Some(n("2")));
    assert_eq!(
        front_part(imported.design(), &c.sections[0].fronts[0].id, "rail-top").finished_width,
        n("2")
    );
    assert!(s.undo());
    assert_eq!(
        front_part(s.design(), &front, "rail-top").finished_width,
        n("1 1/2")
    );
    assert!(s.redo());
    assert_eq!(
        front_part(s.design(), &front, "rail-top").finished_width,
        n("2")
    );
    let mut next = s.project().clone();
    let f = &mut next.cabinet_mut(&id).unwrap().sections[0].fronts[0];
    f.drawer_rail_width = None;
    f.height = Some(n("8"));
    s.apply(s.preview_project(next)).unwrap();
    assert_eq!(
        front_part(s.design(), &front, "rail-top").finished_width,
        n("2")
    );
}
#[test]
fn old_profiles_retain_dimensions_and_old_schemas_reject_new_fields() {
    let input = include_str!("../examples/three-drawer.cabinet.json");
    let original: Project = serde_json::from_str(input).unwrap();
    let loaded = persistence::parse_project(input).unwrap();
    let old_fronts: Vec<_> = engine::calculate(&original)
        .parts
        .into_iter()
        .filter(|p| p.role.starts_with("front-"))
        .collect();
    let loaded_fronts: Vec<_> = engine::calculate(&loaded)
        .parts
        .into_iter()
        .filter(|p| p.role.starts_with("front-"))
        .collect();
    assert_eq!(old_fronts, loaded_fronts);
    assert!(
        loaded
            .profiles
            .iter()
            .all(|p| p.drawer_rail_default == DrawerRailDefault::FullWidth)
    );
    let mut value = serde_json::to_value(&loaded).unwrap();
    value["format_version"] = 9.into();
    assert!(persistence::parse_project(&value.to_string()).is_ok());
    value["profiles"][0]["drawer_rail_default"] = "height_aware".into();
    assert!(persistence::parse_project(&value.to_string()).is_err());
}
#[test]
fn invalid_rail_widths_are_rejected_without_mutating_accepted_project() {
    let (p, id, _) = fixture("6");
    let mut s = Session::new(p);
    let before = s.project().clone();
    for width in ["0", "-1", "2 1/2", "3", "1/2"] {
        let mut next = before.clone();
        next.cabinet_mut(&id).unwrap().sections[0].fronts[0].drawer_rail_width = Some(n(width));
        assert!(s.apply(s.preview_project(next)).is_err(), "{width}");
        assert_eq!(s.project(), &before);
    }
    let mut next = before.clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[1].drawer_rail_width = Some(n("1 1/2"));
    assert!(s.apply(s.preview_project(next)).is_err());
    let mut next = before.clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[0].height = Some(n("3"));
    assert!(
        s.apply(s.preview_project(next)).is_err(),
        "Auto cannot hide an impossible panel opening"
    );
    let mut next = before.clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[0].kind = FrontKind::FalseFront;
    let false_front = engine::calculate(&next);
    let front_id = &next.cabinet(&id).unwrap().2.sections[0].fronts[0].id;
    assert_eq!(
        front_part(&false_front, front_id, "rail-top").finished_width,
        n("2 1/4")
    );
}
#[test]
fn changed_started_rails_retain_physical_history_and_part_keys() {
    let (p, id, front) = fixture("6");
    let mut s = Session::new(p);
    let part = front_part(s.design(), &front, "rail-top").clone();
    s.mark_progress(&part.id, BuildState::Cut).unwrap();
    let fact = s.project().progress[&part.id].clone();
    let mut next = s.project().clone();
    next.cabinet_mut(&id).unwrap().sections[0].fronts[0].drawer_rail_width = Some(n("2"));
    let preview = s.preview_project(next);
    assert!(preview.impacts().iter().any(|i| i.part_id == part.id));
    s.apply(preview).unwrap();
    assert_eq!(s.project().progress[&part.id], fact);
    assert!(!s.project().build_history.is_empty());
    assert_eq!(front_part(s.design(), &front, "rail-top").id, part.id);
}
#[test]
fn both_printed_elevations_show_the_same_three_inch_panel() {
    let (p, id, _) = fixture("6");
    let s = Session::new(p);
    let p = s.project();
    let run = &p.rooms[0].runs[0];
    for scene in [
        drawing::cabinet_scene(p, s.design(), &id, View::Front, None, false),
        drawing::elevation_scene(p, s.design(), &run.id, 0, None, false),
    ] {
        assert!(scene.shapes.iter().any(|shape| matches!(shape, Shape::Rect { w, h, .. } if (*w-19.5).abs()<1e-8 && (*h-3.).abs()<1e-8)));
    }
}
