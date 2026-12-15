use sawdraft::{
    appliances, defaults, drawing, layout, measure::Length, model::*, persistence, placement,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn project() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Kitchen island", RunKind::Island);
    r.id = "island".into();
    r.length = n("96");
    r.fitting_allowance = Length::ZERO;
    r.row_gap = n("3");
    p.rooms[0].runs = vec![r];
    p
}
fn cab(id: &str, row: u8, x: &str, w: &str, d: &str) -> Cabinet {
    let mut c = Cabinet::preset(CabinetKind::Base, id);
    c.id = id.into();
    c.row = row;
    c.offset = n(x);
    c.width = n(w);
    c.depth = n(d);
    c
}
#[test]
fn island_with_only_a_front_appliance_anchors_rear_cabinets_after_its_envelope() {
    let mut p = project();
    let r = &mut p.rooms[0].runs[0];
    let mut appliance = appliances::preset(ApplianceKind::Refrigerator, r, 0, n("0"));
    appliance.depth = n("30");
    r.appliance_openings.push(appliance);
    r.cabinets.push(cab("back", 1, "6", "24", "18"));
    let r = &p.rooms[0].runs[0];
    let a = placement::body_origin(&p, r, &r.cabinets[0]);
    assert_eq!(a, [n("66"), n("33")]);
}
#[test]
fn panelled_unequal_depth_island_uses_real_front_and_back_envelopes() {
    let mut p = project();
    for mut c in [
        cab("front", 0, "12", "30", "24"),
        cab("rear", 1, "6", "24", "18"),
    ] {
        c.surfaces.left = Surface::PlainPanel;
        c.surfaces.right = Surface::PlainPanel;
        c.surfaces.back = Surface::PlainPanel;
        p.rooms[0].runs[0].cabinets.push(c);
    }
    let r = &p.rooms[0].runs[0];
    let a = placement::envelope(&p, r, &r.cabinets[0]);
    let b = placement::envelope(&p, r, &r.cabinets[1]);
    assert_eq!(
        (a.x, a.y, a.width, a.depth),
        (n("11 1/4"), n("-3/4"), n("31 1/2"), n("25 1/2"))
    );
    assert_eq!(
        placement::body_origin(&p, r, &r.cabinets[1]),
        [n("66"), n("28 1/2")]
    );
    assert_eq!(
        (b.x, b.y, b.width, b.depth),
        (n("65 1/4"), n("27 3/4"), n("25 1/2"), n("19 1/2"))
    );
    assert_eq!(b.y - (a.y + a.depth), n("3"));
    assert_eq!(b.y + b.depth - a.y, n("48"));
}
#[test]
fn front_appliance_enclosure_depth_counts_but_overhead_hood_does_not() {
    let mut p = project();
    let r = &mut p.rooms[0].runs[0];
    let mut o = appliances::preset(ApplianceKind::Dishwasher, r, 0, n("1"));
    o.depth = n("24");
    o.enclosure_panels.push(EnclosurePanel {
        id: "panel".into(),
        side: Alignment::Right,
        material_id: "ply-3/4".into(),
        depth: n("28"),
        height: n("35"),
        mount_height: Length::ZERO,
        source: String::new(),
        verified: false,
    });
    r.appliance_openings.push(o);
    let mut hood = appliances::preset(ApplianceKind::RangeHood, r, 0, n("36"));
    hood.depth = n("40");
    r.appliance_openings.push(hood);
    r.cabinets.push(cab("back", 1, "6", "24", "18"));
    let r = &p.rooms[0].runs[0];
    assert_eq!(placement::body_origin(&p, r, &r.cabinets[0])[1], n("31"));
}
#[test]
fn empty_front_island_is_deterministic_and_negative_back_gap_is_rejected() {
    let mut p = project();
    p.rooms[0].runs[0]
        .cabinets
        .push(cab("rear", 1, "6", "24", "18"));
    let r = &p.rooms[0].runs[0];
    assert_eq!(
        placement::body_origin(&p, r, &r.cabinets[0]),
        [n("66"), n("3")]
    );
    p.rooms[0].runs[0].row_gap = n("-1");
    assert!(
        layout::conflicts(&p, "island")
            .iter()
            .any(|i| i.message.contains("between backs"))
    );
}
#[test]
fn opposing_upper_and_tall_volumes_collide_only_on_the_same_island() {
    let mut p = project();
    let mut upper = cab("upper", 0, "0", "30", "24");
    upper.kind = CabinetKind::Upper;
    upper.mount_height = n("54");
    upper.height = n("30");
    let mut tall = cab("tall", 1, "66", "30", "24");
    tall.kind = CabinetKind::Tall;
    tall.height = n("84");
    p.rooms[0].runs[0].cabinets = vec![upper, tall];
    assert!(
        layout::conflicts(&p, "island")
            .iter()
            .any(|i| i.message.contains("opposite side"))
    );
    p.rooms[0].runs[0].cabinets[0].mount_height = n("90");
    p.rooms[0].runs[0].cabinets[0].height = n("18");
    assert!(
        !layout::conflicts(&p, "island")
            .iter()
            .any(|i| i.message.contains("opposite side"))
    );
    let mut other = p.rooms[0].runs[0].clone();
    other.id = "other".into();
    other.cabinets = vec![other.cabinets.remove(1)];
    other.cabinets[0].row = 0;
    p.rooms[0].runs.push(other);
    p.rooms[0].runs[0].cabinets.remove(1);
    p.rooms[0].runs[0].cabinets[0].mount_height = n("54");
    assert!(
        !layout::conflicts(&p, "island")
            .iter()
            .any(|i| i.message.contains("opposite side"))
    );
}
#[path = "support/island_variations.rs"]
mod variations;
fn body(scene: &drawing::Scene, id: &str) -> (f64, f64, f64, f64) {
    scene
        .shapes
        .iter()
        .find_map(|s| {
            if let drawing::Shape::Polygon {
                points,
                id: Some(key),
                ..
            } = s
            {
                if key == id {
                    let minx = points.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min);
                    let miny = points.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min);
                    let maxx = points
                        .iter()
                        .map(|q| q[0])
                        .fold(f64::NEG_INFINITY, f64::max);
                    let maxy = points
                        .iter()
                        .map(|q| q[1])
                        .fold(f64::NEG_INFINITY, f64::max);
                    if maxy - miny > 10. {
                        return Some((minx, miny, maxx - minx, maxy - miny));
                    }
                }
                None
            } else {
                None
            }
        })
        .unwrap()
}
#[test]
fn island_projections_are_local_mirrored_and_do_not_change_saved_or_report_data() {
    let mut p = variations::fixture("standard");
    p.rooms[0].runs[0].x = n("600");
    p.rooms[0].runs[0].y = n("-400");
    p.rooms[0].runs[0].rotation = 90;
    let original = p.clone();
    let d = sawdraft::engine::calculate(&p);
    let before = serde_json::to_value(&d).unwrap();
    let top = drawing::island_scene(
        &p,
        &d,
        "island",
        drawing::IslandView::Top,
        None,
        true,
        false,
    );
    let front = body(&top, "front-a");
    let rear = body(&top, "back-a");
    assert_eq!(front.2, 30.);
    assert_eq!(front.3, 24.75);
    assert_eq!(rear.0 - front.0, 60.);
    assert_eq!(rear.1 - front.1, 27.75);
    assert!(top.shapes.iter().any(
        |s| matches!(s,drawing::Shape::Text{measurement:Some(m),..}if m.values==vec![n("96")])
    ));
    let left = drawing::island_scene(
        &p,
        &d,
        "island",
        drawing::IslandView::Left,
        None,
        true,
        false,
    );
    let right = drawing::island_scene(
        &p,
        &d,
        "island",
        drawing::IslandView::Right,
        None,
        true,
        false,
    );
    let a = body(&left, "front-a");
    let b = body(&right, "front-a");
    assert_eq!(a.2, b.2);
    assert_eq!(a.0 + b.0 + a.2, left.width);
    assert!(
        left.shapes
            .iter()
            .any(|s| matches!(s,drawing::Shape::Polygon{label,..}if label.contains("kick plate")))
    );
    assert_eq!(p, original);
    assert_eq!(
        serde_json::to_value(sawdraft::engine::calculate(&p)).unwrap(),
        before
    );
    let loaded = persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(loaded, p);
    let after = drawing::island_scene(
        &loaded,
        &sawdraft::engine::calculate(&loaded),
        "island",
        drawing::IslandView::Top,
        None,
        true,
        false,
    );
    assert_eq!(
        serde_json::to_value(after).unwrap(),
        serde_json::to_value(top).unwrap()
    );
}
#[test]
fn overhead_gaps_share_the_existing_upper_row_lane_when_no_front_bases_exist() {
    let mut p = project();
    let mut c = cab("upper", 0, "0", "30", "12");
    c.kind = CabinetKind::Upper;
    c.mount_height = n("54");
    c.height = n("30");
    p.rooms[0].runs[0].cabinets = vec![c];
    let d = sawdraft::engine::calculate(&p);
    let scene = drawing::island_scene(&p, &d, "island", drawing::IslandView::Top, None, true, true);
    let upper = body(&scene, "upper");
    let gap = layout::gaps(&p, "island", 0, n("54"), n("54"))[0].clone();
    let g = body(&scene, &drawing::gap_id(&gap));
    assert_eq!(g.1, upper.1);
}
#[test]
fn empty_end_views_do_not_invent_cabinet_depth_or_height() {
    let p = variations::fixture("empty");
    let d = sawdraft::engine::calculate(&p);
    for v in [drawing::IslandView::Left, drawing::IslandView::Right] {
        let scene = drawing::island_scene(&p, &d, "island", v, None, true, false);
        assert!(!scene.shapes.iter().any(|s| matches!(
            s,
            drawing::Shape::Text {
                measurement: Some(_),
                ..
            }
        )));
        assert!(
            scene
                .shapes
                .iter()
                .any(|s| matches!(s,drawing::Shape::Text{text,..}if text.contains("No cabinets")))
        );
    }
}
