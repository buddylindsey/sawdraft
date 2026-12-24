mod support;
use sawdraft::{
    application::Session, defaults, engine, layout, measure::Length, model::*, persistence,
    placement, project_work,
};
const Z: Length = Length::ZERO;
fn inch(n: i64) -> Length {
    Length::whole(n)
}
fn project(length: i64) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Measured wall", RunKind::Wall);
    r.length = inch(length);
    r.fitting_allowance = Z;
    p.rooms[0].runs.push(r);
    p
}
fn cabinet(p: &mut Project, offset: i64, width: i64) -> String {
    let mut c = Cabinet::preset(CabinetKind::Base, "Cabinet");
    c.offset = inch(offset);
    c.width = inch(width);
    c.width_locked = true;
    let id = c.id.clone();
    p.rooms[0].runs[0].cabinets.push(c);
    id
}
fn offset(p: &Project, id: &str) -> Length {
    p.cabinet(id).unwrap().2.offset
}
#[test]
fn equal_and_unequal_reordering_preserves_objects_bases_and_undo() {
    for (a, b) in [(30, 30), (24, 36)] {
        let mut p = project(144);
        let first = cabinet(&mut p, 0, a);
        let second = cabinet(&mut p, a, b);
        let outside = cabinet(&mut p, 100, 30);
        layout::materialize_platforms(&mut p);
        let mut other_run = Run::new("Unchanged wall", RunKind::Wall);
        other_run.y = inch(80);
        p.rooms[0].runs.push(other_run.clone());
        p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0]
            .platform
            .setback = inch(3);
        let before = p.cabinet(&first).unwrap().2.clone();
        let neighbor = p.cabinet(&second).unwrap().2.clone();
        let unaffected = p.cabinet(&outside).unwrap().2.clone();
        let candidate = layout::move_or_reorder_cabinet(&p, &first, inch(b)).unwrap();
        assert_eq!(candidate.rooms[0].runs[1], other_run);
        assert_eq!(offset(&candidate, &second), Z);
        assert_eq!(offset(&candidate, &first), inch(b));
        let mut moved = before;
        moved.offset = inch(b);
        let mut other = neighbor;
        other.offset = Z;
        assert_eq!(candidate.cabinet(&first).unwrap().2, &moved);
        assert_eq!(candidate.cabinet(&second).unwrap().2, &other);
        assert_eq!(candidate.cabinet(&outside).unwrap().2, &unaffected);
        let run = &candidate.rooms[0].runs[0];
        let base = run
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.members == [first.clone()])
            .unwrap();
        assert_eq!(base.offset, inch(b));
        assert_eq!(base.platform.setback, inch(3));
        let mut session = Session::new(p.clone());
        session
            .apply(session.preview_project(candidate.clone()))
            .unwrap();
        assert_eq!(offset(session.project(), &first), inch(b));
        assert!(session.undo());
        assert_eq!(offset(session.project(), &first), Z);
        assert!(session.redo());
        assert_eq!(offset(session.project(), &second), Z);
    }
}
#[test]
fn free_move_precedes_reorder_and_invalid_preview_leaves_prior_project() {
    let mut p = project(120);
    let first = cabinet(&mut p, 0, 24);
    let second = cabinet(&mut p, 24, 36);
    let candidate = layout::move_or_reorder_cabinet(&p, &first, inch(80)).unwrap();
    assert_eq!(offset(&candidate, &first), inch(80));
    assert_eq!(offset(&candidate, &second), inch(24));
    p.cabinet_mut(&second).unwrap().position_locked = true;
    let mut session = Session::new(p.clone());
    assert!(layout::move_or_reorder_cabinet(session.project(), &first, inch(36)).is_err());
    assert_eq!(*session.project(), p);
    assert!(!session.undo());
    assert!(layout::move_or_reorder_cabinet(&p, &second, inch(-100)).is_err());
}
#[test]
fn fixed_appliance_interrupts_reordering() {
    let mut p = project(96);
    let first = cabinet(&mut p, 0, 24);
    cabinet(&mut p, 48, 24);
    let run = p.rooms[0].runs[0].id.clone();
    // Use the same targeted insertion operation as the user-facing gap flow.
    let gap = layout::gaps(&p, &run, 0, Z, inch(34))
        .into_iter()
        .find(|g| g.start == inch(24))
        .unwrap();
    let opening = ApplianceOpening {
        id: new_id("opening"),
        name: "Dishwasher".into(),
        kind: ApplianceKind::Dishwasher,
        row: 0,
        offset: inch(24),
        width: inch(24),
        depth: inch(24),
        mount_height: Z,
        height: inch(34),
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
        reserved_space: false,
        service_zones: vec![],
        door_swing_zones: vec![],
        enclosure_panels: vec![],
    };
    p = layout::place_in_gap(&p, &gap, &layout::GapItem::opening(opening.clone())).unwrap();
    assert!(layout::move_or_reorder_cabinet(&p, &first, inch(48)).is_err());
    assert_eq!(p.rooms[0].runs[0].appliance_openings, [opening]);
    assert_eq!(offset(&p, &first), Z);
}
#[test]
fn delete_leaves_exact_thirty_inch_opening_and_partial_fill_remains_clickable() {
    let mut p = project(90);
    cabinet(&mut p, 0, 30);
    let middle = cabinet(&mut p, 30, 30);
    let last = cabinet(&mut p, 60, 30);
    let run = p.rooms[0].runs[0].id.clone();
    p = layout::delete_cabinet(&p, &middle).unwrap();
    assert_eq!(offset(&p, &last), inch(60));
    let gap = layout::gaps(&p, &run, 0, Z, inch(34)).remove(0);
    assert_eq!((gap.start, gap.end), (inch(30), inch(60)));
    let c = Cabinet::preset(CabinetKind::Base, "Replacement");
    let fitted = layout::fit_cabinet_to_gap(&p, &gap, &c).unwrap();
    assert_eq!(fitted.width, inch(30));
    let mut partial = fitted;
    partial.width = inch(18);
    p = layout::place_in_gap(&p, &gap, &layout::GapItem::cabinet(partial)).unwrap();
    assert_eq!(
        layout::gaps(&p, &run, 0, Z, inch(34))
            .iter()
            .map(|g| (g.start, g.end))
            .collect::<Vec<_>>(),
        [(inch(48), inch(60))]
    );
}
#[test]
fn real_feeling_144_inch_run_has_actual_twelve_inch_gap() {
    let mut p = project(144);
    for (offset, width) in [(0, 36), (36, 30), (78, 36), (114, 30)] {
        cabinet(&mut p, offset, width);
    }
    let gaps = layout::gaps(&p, &p.rooms[0].runs[0].id, 0, Z, inch(34));
    assert_eq!(
        gaps.iter().map(|g| (g.start, g.end)).collect::<Vec<_>>(),
        [(inch(66), inch(78))]
    );
    let c = Cabinet::preset(CabinetKind::Base, "Gap cabinet");
    let fitted = layout::fit_cabinet_to_gap(&p, &gaps[0], &c).unwrap();
    assert_eq!(fitted.width, inch(12));
}
#[test]
fn local_ceiling_resizes_only_its_automatic_upper_and_roundtrips() {
    let mut p = project(72);
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Full height upper");
    upper.height = inch(54);
    upper.mount_height = inch(54);
    let id = upper.id.clone();
    p.rooms[0].runs[0].cabinets.push(upper.clone());
    let mut second = Run::new("Other wall", RunKind::Wall);
    second.y = inch(80);
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Other full height upper");
    upper.height = inch(54);
    upper.mount_height = inch(54);
    let other_id = upper.id.clone();
    second.cabinets.push(upper);
    p.rooms[0].runs.push(second);
    let mut session = Session::new(p);
    let mut candidate = session.project().clone();
    candidate.rooms[0].runs[0].ceiling_override = Some(inch(96));
    session.apply(session.preview_project(candidate)).unwrap();
    assert_eq!(session.project().cabinet(&id).unwrap().2.height, inch(42));
    assert_eq!(
        session.project().cabinet(&other_id).unwrap().2.height,
        inch(54)
    );
    assert_eq!(session.project().rooms[0].ceiling, inch(108));
    let saved = serde_json::to_string(session.project()).unwrap();
    assert_eq!(
        persistence::parse_project(&saved).unwrap(),
        *session.project()
    );
    assert!(session.undo());
    assert_eq!(session.project().cabinet(&id).unwrap().2.height, inch(54));
}
#[test]
fn v3_migration_preserves_physical_facts_inherited_ceiling_and_handoff_basis() {
    let mut p = project(72);
    cabinet(&mut p, 0, 30);
    p.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    p.rooms[0].ceiling = inch(101);
    let mut session = Session::new(p);
    let part = session
        .design()
        .parts
        .iter()
        .find(|part| part.ready)
        .unwrap()
        .id
        .clone();
    session.mark_progress(&part, BuildState::Cut).unwrap();
    session.record_handoff().unwrap();
    let before = session.project();
    let basis = project_work::source_basis(before);
    let mut value = serde_json::to_value(before).unwrap();
    value["format_version"] = 3.into();
    support::pre_v5(&mut value);
    let loaded = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(loaded.format_version, 20);
    assert_eq!(
        loaded.rooms[0].runs[0].effective_ceiling(loaded.rooms[0].ceiling),
        inch(101)
    );
    assert_eq!(loaded.workshop_handoff, before.workshop_handoff);
    assert_eq!(loaded.material_records, before.material_records);
    assert_eq!(loaded.progress, before.progress);
    assert!(!loaded.progress.is_empty());
    assert_eq!(project_work::source_basis(&loaded), basis);
    assert!(project_work::handoff_is_current(
        &loaded,
        &engine::calculate(&loaded)
    ));
    value["rooms"][0]["runs"][0]["ceiling_override"] = "96 in".into();
    assert!(persistence::parse_project(&value.to_string()).is_err()); // frozen v3 contract
}
#[test]
fn raised_window_keeps_base_band_usable_and_rotated_opening_uses_exact_coordinates() {
    for rotation in [0, 90, 180, 270] {
        let mut p = project(120);
        p.rooms[0].width = inch(300);
        p.rooms[0].depth = inch(300);
        let r = &mut p.rooms[0].runs[0];
        r.rotation = rotation;
        r.x = inch(120);
        r.y = inch(120);
        let run = r.id.clone();
        p = layout::add_wall_opening(
            &p,
            &run,
            0,
            ObstacleKind::Window,
            "Window",
            inch(30),
            inch(36),
            inch(30),
            inch(42),
        )
        .unwrap();
        let obstacle = p.rooms[0].obstacles[0].clone();
        let local = placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &obstacle).unwrap();
        assert_eq!(
            (local.x, local.width, local.z, local.height),
            (inch(30), inch(36), inch(42), inch(30))
        );
        assert_eq!(layout::gaps(&p, &run, 0, Z, inch(34)).len(), 1);
        assert_eq!(
            layout::gaps(&p, &run, 0, inch(54), inch(42))
                .iter()
                .map(|g| (g.start, g.end))
                .collect::<Vec<_>>(),
            [(Z, inch(30)), (inch(66), inch(120))]
        );
        let id = cabinet(&mut p, 30, 36);
        assert!(
            !layout::conflicts(&p, &run)
                .iter()
                .any(|i| i.entity_id == id && i.severity == Severity::Error)
        );
        p = layout::move_wall_opening(&p, &run, 0, &obstacle.id, inch(70)).unwrap();
        let moved =
            placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &p.rooms[0].obstacles[0])
                .unwrap();
        assert_eq!(moved.x, inch(70));
        assert_eq!(p.rooms[0].obstacles[0].id, obstacle.id);
        let saved = serde_json::to_string(&p).unwrap();
        assert_eq!(persistence::parse_project(&saved).unwrap(), p);
    }
}
#[test]
fn measured_door_blocks_insertions_and_remote_obstacles_do_not_consume_the_wall() {
    let mut p = project(120);
    let run = p.rooms[0].runs[0].id.clone();
    p = layout::add_wall_opening(
        &p,
        &run,
        0,
        ObstacleKind::Door,
        "Room door",
        inch(30),
        inch(36),
        inch(80),
        Z,
    )
    .unwrap();
    let wall =
        placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &p.rooms[0].obstacles[0]).unwrap();
    assert_eq!((wall.x, wall.width), (inch(30), inch(36)));
    assert_eq!(
        layout::gaps(&p, &run, 0, Z, inch(34))
            .iter()
            .map(|g| (g.start, g.end))
            .collect::<Vec<_>>(),
        [(Z, inch(30)), (inch(66), inch(120))]
    );
    let mut remote = p.rooms[0].obstacles[0].clone();
    remote.id = new_id("obstacle");
    remote.y = inch(100);
    assert!(placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 0, &remote).is_none());
    let id = cabinet(&mut p, 0, 30);
    assert!(layout::move_cabinet(&p, &id, inch(30)).is_err());
    let before = p.clone();
    assert!(layout::move_wall_opening(&p, &run, 0, &p.rooms[0].obstacles[0].id, inch(20)).is_err());
    assert_eq!(p, before);
}
#[test]
fn measured_depth_can_block_a_base_without_blocking_its_shallower_upper_band() {
    let mut p = project(120);
    let base = cabinet(&mut p, 0, 24);
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Shallow upper");
    upper.offset = inch(70);
    upper.width = inch(36);
    upper.height = inch(42);
    let id = upper.id.clone();
    p.rooms[0].runs[0].cabinets.push(upper);
    let r = &p.rooms[0].runs[0];
    let run = r.id.clone();
    let (x, y) = (r.x, r.y);
    p.rooms[0].obstacles.push(Obstacle {
        wall_face: None,
        id: new_id("obstacle"),
        name: "Measured recess".into(),
        kind: ObstacleKind::Window,
        x: x + inch(30),
        y: y + inch(20),
        z: Z,
        width: inch(36),
        depth: inch(1),
        height: inch(100),
        clearance: Z,
    });
    let upper_gap = layout::gaps(&p, &run, 0, inch(54), inch(42)).remove(0);
    assert_eq!((upper_gap.start, upper_gap.end), (Z, inch(70)));
    let moved = layout::move_cabinet(&p, &id, inch(30)).unwrap();
    assert_eq!(offset(&moved, &id), inch(30));
    assert!(layout::move_cabinet(&p, &base, inch(30)).is_err());
    assert!(
        !engine::calculate(&moved)
            .issues
            .iter()
            .any(|i| i.entity_id == id && i.severity == Severity::Error)
    );
}
#[test]
fn opposing_face_wall_opening_uses_reversed_run_axis_and_undo() {
    let mut p = project(120);
    let r = &mut p.rooms[0].runs[0];
    r.kind = RunKind::Island;
    let run = r.id.clone();
    let mut base = Cabinet::preset(CabinetKind::Base, "Front row");
    base.width = inch(24);
    r.cabinets.push(base);
    p = layout::add_wall_opening(
        &p,
        &run,
        1,
        ObstacleKind::Window,
        "Rear window",
        inch(20),
        inch(30),
        inch(24),
        inch(50),
    )
    .unwrap();
    let o = &p.rooms[0].obstacles[0];
    let id = o.id.clone();
    let local = placement::obstacle_in_run(&p, &p.rooms[0].runs[0], 1, o).unwrap();
    assert_eq!((local.x, local.width), (inch(20), inch(30)));
    let mut session = Session::new(p);
    let moved = layout::move_wall_opening(session.project(), &run, 1, &id, inch(60)).unwrap();
    session.apply(session.preview_project(moved)).unwrap();
    assert_eq!(
        placement::obstacle_in_run(
            session.project(),
            &session.project().rooms[0].runs[0],
            1,
            &session.project().rooms[0].obstacles[0]
        )
        .unwrap()
        .x,
        inch(60)
    );
    assert!(session.undo());
    assert_eq!(
        placement::obstacle_in_run(
            session.project(),
            &session.project().rooms[0].runs[0],
            1,
            &session.project().rooms[0].obstacles[0]
        )
        .unwrap()
        .x,
        inch(20)
    );
}

#[test]
fn obstacle_projection_gaps_and_drag_keep_applied_back_and_front_depths() {
    for (name, y) in [
        ("Back panel obstruction", Length::inch(97, 4)),
        ("Front projection obstruction", Length::inch(-1, 2)),
    ] {
        let mut p = project(90);
        let id = cabinet(&mut p, 0, 30);
        p.rooms[0].runs[0].y = inch(30);
        p.cabinet_mut(&id).unwrap().surfaces.back = Surface::PlainPanel;
        let run = p.rooms[0].runs[0].clone();
        let world = placement::local_to_room(
            &run,
            &Zone {
                name: name.into(),
                x: inch(45),
                y,
                z: inch(10),
                width: inch(20),
                depth: Length::inch(1, 4),
                height: inch(20),
            },
        );
        let obstacle = Obstacle {
            wall_face: None,
            id: new_id("window"),
            name: name.into(),
            kind: ObstacleKind::Window,
            x: world.x,
            y: world.y,
            width: world.width,
            depth: world.depth,
            z: world.z,
            height: world.height,
            clearance: Z,
        };
        p.rooms[0].obstacles.push(obstacle.clone());
        assert!(placement::raw_obstacle_in_run(&p, &run, 0, &obstacle).is_some());
        let gaps = layout::gaps(&p, &run.id, 0, Z, Length::inch(69, 2));
        assert_eq!(
            gaps.iter().map(|g| (g.start, g.end)).collect::<Vec<_>>(),
            [(inch(30), inch(45)), (inch(65), inch(90))]
        );
        assert!(layout::move_or_reorder_cabinet(&p, &id, inch(40)).is_err());
        let mut colliding = p.clone();
        colliding.cabinet_mut(&id).unwrap().offset = inch(40);
        assert!(
            layout::conflicts(&colliding, &run.id)
                .iter()
                .any(|i| i.entity_id == id && i.message.contains(name))
        );
        assert!(
            engine::calculate(&colliding)
                .issues
                .iter()
                .any(|i| i.entity_id == id && i.message.contains(name))
        );
    }
}
