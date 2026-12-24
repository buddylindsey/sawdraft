use sawdraft::{
    application::Session, crown, defaults, engine, layout, measure::Length, model::*, persistence,
    placement,
};
fn n(v: i64) -> Length {
    Length::whole(v)
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut a = Run::new("A", RunKind::Wall);
    a.id = "a".into();
    a.x = n(12);
    a.y = n(12);
    let mut c = Cabinet::preset(CabinetKind::Base, "A base");
    c.id = "base-a".into();
    c.width = n(30);
    a.cabinets.push(c.clone());
    let mut b = a.clone();
    b.id = "b".into();
    b.name = "B".into();
    b.cabinets[0].id = "base-b".into();
    for s in &mut b.cabinets[0].sections {
        s.id = new_id("s");
        for f in &mut s.fronts {
            f.id = new_id("f");
        }
    }
    p.rooms[0].runs = vec![a, b];
    p
}
#[test]
fn all_walls_are_independent_including_old_files_with_either_placement_flag() {
    let p = fixture();
    assert!(
        !engine::calculate(&p)
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error && i.field == "placement")
    );
    for flag in [None, Some(true), Some(false)] {
        let mut value = serde_json::to_value(&p).unwrap();
        value["format_version"] = if flag.is_none() { 12 } else { 13 }.into();
        if let Some(flag) = flag {
            for run in value["rooms"][0]["runs"].as_array_mut().unwrap() {
                run["room_positioned"] = flag.into();
            }
        }
        let loaded = persistence::parse_project(&value.to_string()).unwrap();
        assert_eq!(loaded.rooms, p.rooms);
        assert_eq!(loaded.format_version, 23);
        let saved = serde_json::to_string(&loaded).unwrap();
        assert!(!saved.contains("room_positioned"));
        assert_eq!(persistence::parse_project(&saved).unwrap(), loaded);
        let mut session = Session::new(loaded);
        let mut candidate = session.project().clone();
        candidate.cabinet_mut("base-b").unwrap().width = n(36);
        session.apply(session.preview_project(candidate)).unwrap();
        assert_eq!(session.project().cabinet("base-a").unwrap().2.width, n(30));
    }
    let mut value = serde_json::to_value(&p).unwrap();
    value["rooms"][0]["runs"][0]["room_positioned"] = true.into();
    assert!(
        persistence::parse_project(&value.to_string()).is_err(),
        "v14 rejects the retired field"
    );
    let mut c = Cabinet::preset(CabinetKind::Base, "Overlapping same wall");
    c.width = n(30);
    let gap = layout::Gap {
        run_id: "b".into(),
        row: 0,
        z: n(0),
        height: n(35),
        start: n(0),
        end: n(30),
    };
    assert!(layout::place_in_gap(&p, &gap, &layout::GapItem::cabinet(c)).is_err());
}
#[test]
fn independent_bounds_and_crown_use_local_wall_width_and_ceiling() {
    let mut p = fixture();
    p.rooms[0].width = n(20);
    p.rooms[0].depth = n(20);
    p.rooms[0].runs.truncate(1);
    let r = &mut p.rooms[0].runs[0];
    r.x = n(500);
    r.y = n(500);
    r.cabinets.clear();
    let mut c = Cabinet::preset(CabinetKind::Upper, "Upper");
    c.id = "upper".into();
    c.width = n(30);
    c.height = n(54);
    c.mount_height = n(54);
    r.cabinets.push(c);
    assert!(placement::cabinet_within_run(
        &p,
        &p.rooms[0].runs[0],
        p.cabinet("upper").unwrap().2
    ));
    let p = crown::configure(
        &p,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    assert!(
        !engine::calculate(&p)
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error && i.field == "crown.fit")
    );
    let mut bad = p.clone();
    bad.cabinet_mut("upper").unwrap().offset = n(140);
    assert!(!placement::cabinet_within_run(
        &bad,
        &bad.rooms[0].runs[0],
        bad.cabinet("upper").unwrap().2
    ));
}
#[test]
fn owner_volumes_do_not_leak_between_independent_elevations_but_still_reserve_their_wall() {
    let mut p = fixture();
    for r in &mut p.rooms[0].runs {
        r.cabinets.clear();
    }
    let mut p = layout::add_wall_opening(
        &p,
        "a",
        0,
        ObstacleKind::Window,
        "Window",
        n(30),
        n(36),
        n(30),
        n(42),
    )
    .unwrap();
    p.rooms[0].obstacles[0].depth = n(3);
    p.rooms[0].obstacles[0].clearance = n(1);
    let o = &p.rooms[0].obstacles[0];
    assert!(placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, o).is_some());
    assert!(placement::obstacle_in_run(&p, &p.rooms[0].runs[1], 0, o).is_none());
    // Even measured depth/clearance stays with its owner, independent of origins.
    assert!(
        placement::obstacle_in_run(&p, &p.rooms[0].runs[1], 0, &p.rooms[0].obstacles[0]).is_none()
    );
    p.rooms[0].obstacles[0].wall_face = None;
    assert!(placement::obstacle_owner(&p, &p.rooms[0].obstacles[0]).is_none());
    assert!(
        placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &p.rooms[0].obstacles[0]).is_none()
    );
    assert!(
        engine::calculate(&p)
            .issues
            .iter()
            .any(|i| i.field == "obstacles.owner" && i.severity == Severity::Provisional)
    );
    p.rooms[0].runs[1].y = n(90);
    assert_eq!(
        placement::obstacle_owner(&p, &p.rooms[0].obstacles[0])
            .unwrap()
            .run_id,
        "a"
    );
    assert!(
        placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &p.rooms[0].obstacles[0]).is_some()
    );
}

#[test]
fn retiring_placement_mode_preserves_recorded_physical_work_and_handoff_evidence() {
    let mut s = Session::new(fixture());
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| p.ready && p.role.contains("side"))
        .unwrap()
        .id
        .clone();
    s.mark_progress(&part, BuildState::Cut).unwrap();
    s.record_handoff().unwrap();
    let mut value = serde_json::to_value(s.project()).unwrap();
    value["format_version"] = 13.into();
    value["rooms"][0]["runs"][0]["room_positioned"] = false.into();
    // A stored older handoff fingerprint is evidence; loading must not rewrite it.
    value["workshop_handoff"]["source_basis"] = "older-saved-placement-basis".into();
    let loaded = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(loaded.progress, s.project().progress);
    assert_eq!(loaded.build_history, s.project().build_history);
    assert_eq!(
        serde_json::to_value(&loaded.workshop_handoff).unwrap(),
        value["workshop_handoff"]
    );
    assert!(!sawdraft::project_work::handoff_is_current(
        &loaded,
        &engine::calculate(&loaded)
    ));
}

#[test]
fn ambiguous_plumbing_can_be_assigned_without_changing_its_measured_geometry() {
    let mut p = fixture();
    for r in &mut p.rooms[0].runs {
        r.cabinets.clear();
    }
    let record = Obstacle {
        wall_face: None,
        id: "plumbing".into(),
        name: "Pipe chase".into(),
        kind: ObstacleKind::Plumbing,
        x: n(42),
        y: n(12),
        z: n(0),
        width: n(10),
        depth: n(4),
        height: n(80),
        clearance: n(1),
    };
    p.rooms[0].obstacles.push(record.clone());
    assert!(placement::obstacle_owner(&p, &record).is_none());
    let assigned = layout::assign_site_record(&p, "b", 0, "plumbing").unwrap();
    persistence::validate_references(&assigned).unwrap();
    let mut actual = assigned.rooms[0].obstacles[0].clone();
    assert_eq!(actual.wall_face.take().unwrap().run_id, "b");
    assert_eq!(actual, record);
    assert!(
        placement::obstacle_in_run(
            &assigned,
            &assigned.rooms[0].runs[0],
            0,
            &assigned.rooms[0].obstacles[0]
        )
        .is_none()
    );
    assert!(
        placement::obstacle_in_run(
            &assigned,
            &assigned.rooms[0].runs[1],
            0,
            &assigned.rooms[0].obstacles[0]
        )
        .is_some()
    );
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(&assigned).unwrap()).unwrap(),
        assigned
    );
}
