use sawdraft::{
    application::{Session, scoped_export},
    defaults, drawing, engine, layout,
    measure::Length,
    model::*,
    persistence, placement, project_work,
};
fn n(v: i64) -> Length {
    Length::whole(v)
}
fn project(two: bool) -> Project {
    let mut p = defaults::legacy_project();
    let mut a = Run::new("Original wall", RunKind::Wall);
    a.id = "a".into();
    a.length = n(120);
    a.x = n(0);
    a.y = n(0);
    p.rooms[0].runs = vec![a.clone()];
    if two {
        a.id = "b".into();
        a.name = "New wall".into();
        p.rooms[0].runs.push(a);
    }
    p
}
fn window(p: &Project, run: &str) -> Project {
    layout::add_wall_opening(
        p,
        run,
        0,
        ObstacleKind::Window,
        "Window",
        n(30),
        n(36),
        n(30),
        n(42),
    )
    .unwrap()
}
fn visible(p: &Project, run: &str, id: &str) -> bool {
    drawing::elevation_scene(p, &engine::calculate(p), run, 0, None, true)
        .shapes
        .iter()
        .any(|s| matches!(s,drawing::Shape::Rect{id:Some(key),..} if key == id))
}
#[test]
fn owned_windows_draw_on_their_wall_and_cannot_be_edited_through_another() {
    let p = window(&project(true), "a");
    let o = p.rooms[0].obstacles[0].clone();
    assert_eq!(
        o.wall_face,
        Some(WallFace {
            run_id: "a".into(),
            row: 0
        })
    );
    assert!(visible(&p, "a", &o.id));
    assert!(!visible(&p, "b", &o.id));
    assert!(
        layout::edit_wall_opening(&p, "b", 0, &o.id, n(50), n(36), n(30), n(42))
            .unwrap_err()
            .contains("another wall")
    );
    assert!(layout::move_wall_opening(&p, "b", 0, &o.id, n(50)).is_err());
    assert!(layout::assign_wall_opening(&p, "b", 0, &o.id).is_err());
    assert_eq!(p.rooms[0].obstacles[0], o);
    let moved = layout::move_wall_opening(&p, "a", 0, &o.id, n(50)).unwrap();
    assert_eq!(moved.rooms[0].obstacles[0].id, o.id);
    assert_eq!(moved.rooms[0].obstacles[0].x, n(50));
    assert!(!visible(&moved, "b", &o.id));
    let mut s = Session::new(p.clone());
    s.apply(s.preview_project(moved)).unwrap();
    assert!(s.undo());
    assert_eq!(s.project().rooms[0].obstacles[0], o);
    assert!(s.redo());
    assert_eq!(s.project().rooms[0].obstacles[0].x, n(50));
}
#[test]
fn new_ownership_roundtrips_and_the_frozen_old_contract_rejects_it() {
    let p = window(&project(false), "a");
    let mut value = serde_json::to_value(&p).unwrap();
    assert_eq!(persistence::parse_project(&value.to_string()).unwrap(), p);
    value["format_version"] = 11.into();
    assert!(persistence::parse_project(&value.to_string()).is_err());
    value["rooms"][0]["obstacles"][0]
        .as_object_mut()
        .unwrap()
        .remove("wall_face");
    let legacy = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(legacy.format_version, 23);
    assert!(legacy.rooms[0].obstacles[0].wall_face.is_none());
    let mut old = p.clone();
    old.format_version = 11;
    old.rooms[0].obstacles[0].wall_face = None;
    assert_eq!(
        project_work::source_basis(&old),
        project_work::source_basis(&legacy)
    );
    assert_eq!(old.rooms, legacy.rooms);
    assert!(
        !serde_json::to_string(&legacy)
            .unwrap()
            .contains("wall_face")
    );
}
#[test]
fn legacy_attribution_is_unique_or_explicit_and_retains_measured_geometry() {
    let mut p = window(&project(false), "a");
    let o = &mut p.rooms[0].obstacles[0];
    o.wall_face = None;
    o.depth = n(2);
    o.clearance = n(1);
    let original = p.rooms[0].obstacles[0].clone();
    let mut two_rooms = p.clone();
    let mut other_room = Room::new("Unchanged room");
    let mut other_run = p.rooms[0].runs[0].clone();
    other_run.id = "untouched-wall".into();
    let mut other_window = original.clone();
    other_window.id = "untouched-window".into();
    other_room.runs.push(other_run);
    other_room.obstacles.push(other_window);
    two_rooms.rooms.push(other_room.clone());
    layout::pin_unambiguous_site_records(&mut two_rooms, &p.rooms[0].id);
    assert_eq!(two_rooms.rooms[1], other_room);
    let mut unique = p.clone();
    let room_id = p.rooms[0].id.clone();
    layout::pin_unambiguous_site_records(&mut unique, &room_id);
    assert_eq!(
        unique.rooms[0].obstacles[0]
            .wall_face
            .as_ref()
            .unwrap()
            .run_id,
        "a"
    );
    let mut same = unique.rooms[0].obstacles[0].clone();
    same.wall_face = None;
    assert_eq!(same, original);
    let mut b = p.rooms[0].runs[0].clone();
    b.id = "b".into();
    p.rooms[0].runs.push(b);
    let before = p.clone();
    layout::pin_unambiguous_site_records(&mut p, &room_id);
    assert_eq!(p, before);
    let claimed = layout::assign_wall_opening(&p, "b", 0, &original.id).unwrap();
    let mut same = claimed.rooms[0].obstacles[0].clone();
    assert_eq!(same.wall_face.take().unwrap().run_id, "b");
    assert_eq!(same, original);
    assert!(!visible(&claimed, "a", &original.id));
    assert!(visible(&claimed, "b", &original.id));
}
#[test]
fn ownership_references_must_be_same_room_opening_and_valid_face() {
    let p = window(&project(false), "a");
    for (owner, row, kind) in [
        ("missing", 0, ObstacleKind::Window),
        ("a", 1, ObstacleKind::Window),
        ("a", 2, ObstacleKind::Window),
        ("other-room", 0, ObstacleKind::Window),
    ] {
        let mut bad = p.clone();
        let mut room = Room::new("Other room");
        let mut run = Run::new("Elsewhere", RunKind::Wall);
        run.id = "other-room".into();
        room.runs.push(run);
        bad.rooms.push(room);
        bad.rooms[0].obstacles[0].wall_face = Some(WallFace {
            run_id: owner.into(),
            row,
        });
        bad.rooms[0].obstacles[0].kind = kind;
        assert!(
            persistence::parse_project(&serde_json::to_string(&bad).unwrap()).is_err(),
            "{owner}, {row}, {kind:?}"
        );
    }
}
#[test]
fn owned_openings_stay_on_their_wall_in_full_and_scoped_checks() {
    let mut p = window(&project(true), "a");
    p.rooms[0].obstacles[0].depth = n(2);
    let o = p.rooms[0].obstacles[0].clone();
    // A different wall never acquires this window even at coincident coordinates.
    let mut c = Cabinet::preset(CabinetKind::Upper, "Intersecting upper");
    c.id = "cab-b".into();
    c.offset = n(30);
    c.width = n(36);
    c.mount_height = n(42);
    c.height = n(30);
    p.rooms[0].runs[1].cabinets.push(c);
    assert!(
        !layout::conflicts(&p, "b")
            .iter()
            .any(|i| i.severity == Severity::Error && i.message.contains("Window"))
    );
    assert!(placement::obstacle_in_run(&p, &p.rooms[0].runs[1], 0, &o).is_none());
    p.operating_clearances.push(OperatingClearance {
        id: "clearance".into(),
        cabinet_id: "cab-b".into(),
        side: ClearanceSide::Left,
        adjacent_object_id: Some(o.id.clone()),
        reserved_width: n(0),
        required_gap: n(0),
        opening_degrees: Some(90),
        pull_projection: n(0),
        source: "Measured".into(),
        applicability: "Test".into(),
        site_condition: "Site".into(),
        verified_input_basis: Some("old".into()),
    });
    let (export, _) = scoped_export(&p, &engine::calculate(&p), "run", "b").unwrap();
    persistence::validate_references(&export).unwrap();
    assert!(export.rooms[0].obstacles.is_empty());
    assert!(export.operating_clearances[0].adjacent_object_id.is_none());
    assert!(
        export.operating_clearances[0]
            .verified_input_basis
            .is_none()
    );
    assert!(!visible(&export, "b", &o.id));
    assert_eq!(p.rooms[0].obstacles[0], o);
    let mut remote = p.clone();
    remote.rooms[0].runs[1].y = n(80);
    assert!(placement::obstacle_in_run(&remote, &remote.rooms[0].runs[1], 0, &o).is_none());
}

#[test]
fn assigned_wall_planes_leave_coincident_neighboring_walls_fully_usable_at_all_rotations() {
    for rotation in [0, 90, 180, 270] {
        let mut p = project(true);
        for r in &mut p.rooms[0].runs {
            r.x = n(120);
            r.y = n(120);
            r.rotation = rotation;
        }
        p.rooms[0].width = n(300);
        p.rooms[0].depth = n(300);
        p = window(&p, "a");
        let o = &p.rooms[0].obstacles[0];
        let r = &p.rooms[0].runs[1];
        assert!(
            placement::obstacle_in_run(&p, r, 0, o).is_none(),
            "rotation {rotation}"
        );
        assert_eq!(
            layout::gaps(&p, "b", 0, n(54), n(54))
                .iter()
                .map(|g| (g.start, g.end))
                .collect::<Vec<_>>(),
            vec![(n(0), "119 1/2".parse().unwrap())]
        );
        let gap = layout::gaps(&p, "b", 0, n(54), n(54)).remove(0);
        let mut c = Cabinet::preset(CabinetKind::Upper, "New wall upper");
        c.width = n(36);
        c.offset = n(30);
        c.mount_height = n(54);
        c.height = n(54);
        let next = layout::place_in_gap(&p, &gap, &layout::GapItem::cabinet(c)).unwrap();
        assert!(
            engine::calculate(&next)
                .issues
                .iter()
                .all(|i| i.severity != Severity::Error)
        );
        let mut clearance = p.clone();
        clearance.rooms[0].obstacles[0].clearance = n(1);
        assert!(
            placement::obstacle_in_run(
                &clearance,
                &clearance.rooms[0].runs[1],
                0,
                &clearance.rooms[0].obstacles[0]
            )
            .is_none()
        );
        let scene = drawing::elevation_scene(
            &clearance,
            &engine::calculate(&clearance),
            "b",
            0,
            None,
            true,
        );
        assert!(
            !scene
                .shapes
                .iter()
                .any(|s| matches!(s,drawing::Shape::Text{text,..}if text=="Room clearance"))
        );
    }
    // Rear-face ownership also isolates its symbolic plane from the front face.
    let mut p = project(false);
    p.rooms[0].runs[0].kind = RunKind::Island;
    let p = layout::add_wall_opening(
        &p,
        "a",
        1,
        ObstacleKind::Window,
        "Rear window",
        n(30),
        n(36),
        n(30),
        n(42),
    )
    .unwrap();
    let o = &p.rooms[0].obstacles[0];
    let r = &p.rooms[0].runs[0];
    assert!(placement::obstacle_in_run(&p, r, 0, o).is_none());
    assert!(placement::obstacle_in_run(&p, r, 1, o).is_some());
}
