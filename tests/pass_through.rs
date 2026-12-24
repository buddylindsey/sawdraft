use sawdraft::{
    application::Session, defaults, drawing, engine, layout, measure::Length, model::*,
    persistence, placement,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn project() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Pantry wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("144");
    r.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![r];
    p
}
fn passage(p: &Project) -> Project {
    layout::add_wall_opening(
        p,
        "wall",
        0,
        ObstacleKind::PassThrough,
        "Pantry passage",
        n("36"),
        n("36"),
        n("80"),
        Length::ZERO,
    )
    .unwrap()
}
#[test]
fn passage_reserves_its_floor_opening_but_keeps_space_above_the_header_and_rejects_bad_fit() {
    let mut p = passage(&project());
    assert_eq!(
        layout::gaps(&p, "wall", 0, Length::ZERO, n("35"))
            .iter()
            .map(|g| (g.start, g.end))
            .collect::<Vec<_>>(),
        vec![(n("0"), n("36")), (n("72"), n("144"))]
    );
    assert_eq!(
        layout::gaps(&p, "wall", 0, n("84"), n("24"))
            .iter()
            .map(|g| (g.start, g.end))
            .collect::<Vec<_>>(),
        vec![(n("0"), n("144"))]
    );
    let mut c = Cabinet::preset(CabinetKind::Base, "Adjacent base");
    c.width = n("30");
    c.offset = n("0");
    let id = c.id.clone();
    p.rooms[0].runs[0].cabinets.push(c);
    assert!(layout::move_cabinet(&p, &id, n("36")).is_err());
    let obstacle = &p.rooms[0].obstacles[0];
    assert_eq!(obstacle.depth, Length::ZERO);
    assert!(
        layout::edit_wall_opening(
            &p,
            "wall",
            0,
            &obstacle.id,
            n("36"),
            n("36"),
            n("80"),
            n("1")
        )
        .is_err()
    );
    assert!(
        layout::edit_wall_opening(
            &p,
            "wall",
            0,
            &obstacle.id,
            n("36"),
            n("36"),
            n("109"),
            Length::ZERO
        )
        .is_err()
    );
    assert_eq!(
        persistence::cabinet_document(&p, &id)
            .unwrap()
            .format_version,
        11
    );
}
#[test]
fn pass_through_keeps_identity_through_rotated_edit_move_delete_and_history() {
    for rotation in [0, 90, 180, 270] {
        let mut p = project();
        let r = &mut p.rooms[0].runs[0];
        r.rotation = rotation;
        r.x = n("144");
        r.y = n("144");
        let p = passage(&p);
        let old = p.rooms[0].obstacles[0].clone();
        let mut s = Session::new(p);
        let next = layout::move_wall_opening(s.project(), "wall", 0, &old.id, n("60")).unwrap();
        s.apply(s.preview_project(next)).unwrap();
        let moved = &s.project().rooms[0].obstacles[0];
        let local =
            placement::raw_obstacle_in_run(s.project(), &s.project().rooms[0].runs[0], 0, moved)
                .unwrap();
        assert_eq!(
            (local.x, local.width, local.height),
            (n("60"), n("36"), n("80"))
        );
        assert_eq!(moved.id, old.id);
        let next = layout::delete_wall_opening(s.project(), &old.id).unwrap();
        s.apply(s.preview_project(next)).unwrap();
        assert!(s.project().rooms[0].obstacles.is_empty());
        assert!(s.undo());
        assert_eq!(s.project().rooms[0].obstacles[0].id, old.id);
        assert!(s.undo());
        assert_eq!(s.project().rooms[0].obstacles[0], old);
    }
}
#[test]
fn pass_through_has_no_handle_and_v7_roundtrips_without_reinterpreting_v6_doors() {
    let p = passage(&project());
    let scene = drawing::elevation_scene(&p, &engine::calculate(&p), "wall", 0, None, true);
    let (x, y, w, h) = scene
        .shapes
        .iter()
        .find_map(|s| match s {
            drawing::Shape::Rect {
                x,
                y,
                w,
                h,
                id: Some(id),
                ..
            } if id == &p.rooms[0].obstacles[0].id => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .unwrap();
    assert!(!scene.shapes.iter().any(|s|matches!(s,drawing::Shape::Line{x1,y1,x2,y2,..}if *x1>x && *x1<x+w && *x2>x && *x2<x+w && (*y1-(y+h/2.)).abs()<0.01 && (*y2-*y1).abs()<0.01)),"No door handle or window crossbar in the passage");
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    let mut value = serde_json::to_value(&p).unwrap();
    value["profiles"][0]
        .as_object_mut()
        .unwrap()
        .remove("drawer_rail_default");
    value["rooms"][0]["obstacles"][0]
        .as_object_mut()
        .unwrap()
        .remove("wall_face");
    value["format_version"] = 6.into();
    assert!(persistence::parse_project(&value.to_string()).is_err());
    value["rooms"][0]["obstacles"][0]["kind"] = "door".into();
    let loaded = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(loaded.format_version, 21);
    assert_eq!(loaded.rooms[0].obstacles[0].kind, ObstacleKind::Door);
    assert_eq!(loaded.rooms[0].obstacles[0].id, p.rooms[0].obstacles[0].id);
    value["format_version"] = 7.into();
    value["rooms"][0]["obstacles"][0]["kind"] = "pass_through".into();
    value["rooms"][0]["obstacles"][0]["z"] = "1 in".into();
    assert!(persistence::parse_project(&value.to_string()).is_err());
}
