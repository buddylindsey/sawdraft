use cabinet_designer::{defaults, engine, measure::Length, model::*};
fn base() -> Project {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Review", RunKind::Wall);
    r.fitting_allowance = Length::ZERO;
    r.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Review cabinet"));
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn fixed_shelf_cannot_intersect_a_drawer_or_another_shelf() {
    let mut p = base();
    p.rooms[0].runs[0].cabinets[0].sections[0]
        .shelves
        .push(Shelf {
            id: "shelf".into(),
            kind: ShelfKind::Fixed,
            elevation: l("5"),
            depth: l("20"),
        });
    let d = engine::calculate(&p);
    assert!(d.issues.iter().any(|i| i.field == "interior.interference"));
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
    let c = &mut p.rooms[0].runs[0].cabinets[0];
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    let mut other = c.sections[0].shelves[0].clone();
    other.id = "other".into();
    c.sections[0].shelves.push(other);
    let d = engine::calculate(&p);
    assert!(d.issues.iter().any(|i| i.field == "interior.interference"));
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
}
#[test]
fn configured_shelf_cannot_duplicate_the_automatic_tall_shelf() {
    let mut p = base();
    let mut c = Cabinet::preset(CabinetKind::Tall, "Tall");
    c.sections[0].shelves.push(Shelf {
        id: "shelf".into(),
        kind: ShelfKind::Adjustable,
        elevation: l("56"),
        depth: l("20"),
    });
    p.rooms[0].runs[0].cabinets = vec![c];
    let d = engine::calculate(&p);
    assert!(
        d.issues.iter().any(|i| i.field == "interior.interference"),
        "{:?}",
        d.issues
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| matches!(p.role.as_str(), "shelf" | "fixed-shelf"))
            .all(|p| !p.ready)
    );
}
fn sink_project() -> Project {
    let mut p = base();
    let c = &mut p.rooms[0].runs[0].cabinets[0];
    c.kind = CabinetKind::Sink;
    c.sections[0].fronts = vec![Front::new(FrontKind::FalseFront)];
    c.sinks = vec![Sink {
        id: "sink".into(),
        name: "Verified fixture".into(),
        mount: SinkMount::DropIn,
        shape: SinkShape::Rectangular,
        faucet_count: 1,
        faucet_style: FaucetStyle::Compact,
        width: l("12"),
        depth: l("8"),
        bowl_width: Some(l("12")),
        bowl_front_back: Some(l("8")),
        bowl_depth: Some(l("10 1/2")),
        minimum_cabinet: Some(l("36")),
        center_x: l("18"),
        center_y: l("12"),
        clearance: Length::ZERO,
        source: "Independent review fixture".into(),
        installation_verified: true,
        support: None,
        plumbing: vec![Zone {
            name: "Drain reserve".into(),
            x: l("1"),
            y: l("10"),
            z: l("10"),
            width: l("1"),
            depth: l("1"),
            height: l("1"),
        }],
        apron: None,
    }];
    p
}
#[test]
fn negative_sink_clearance_cannot_invert_fit_or_interference_zones() {
    let mut p = sink_project();
    let s = &mut p.rooms[0].runs[0].cabinets[0].sinks[0];
    s.bowl_width = Some(l("50"));
    s.clearance = l("-25");
    let d = engine::calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sink.clearance" && i.severity == Severity::Error)
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
}
#[test]
fn support_contact_is_allowed_but_penetrating_basin_or_plumbing_is_blocked() {
    let mut p = sink_project();
    p.rooms[0].runs[0].cabinets[0].sinks[0].support = Some(SinkSupport {
        material_id: "ply34".into(),
        width: l("10"),
        thickness: l("3/4"),
        elevation: l("22"),
        verified: true,
        notes: "Test only".into(),
    });
    let d = engine::calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sink.interference" && i.message.contains("support"))
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
    // Supports below the basin at exact contact have no positive-volume basin intersection.
    p.rooms[0].runs[0].cabinets[0].sinks[0]
        .support
        .as_mut()
        .unwrap()
        .elevation = l("19 1/4");
    let d = engine::calculate(&p);
    assert!(
        !d.issues
            .iter()
            .any(|i| i.field == "sink.interference" && i.message.contains("support")),
        "{:?}",
        d.issues
    );
    p.rooms[0].runs[0].cabinets[0].sinks[0].plumbing[0].z = l("19 1/2");
    let d = engine::calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sink.interference" && i.message.contains("support"))
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
}

#[test]
fn unknown_bowl_envelope_is_provisional_but_measured_collision_is_an_error() {
    let mut p = sink_project();
    let sink = &mut p.rooms[0].runs[0].cabinets[0].sinks[0];
    sink.width = l("40");
    sink.depth = l("24");
    sink.bowl_width = None;
    sink.bowl_front_back = None;
    sink.bowl_depth = None;
    let d = engine::calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sink.position" && i.severity == Severity::Provisional)
    );
    assert!(
        !d.issues
            .iter()
            .any(|i| i.field.starts_with("sink.") && i.severity == Severity::Error),
        "{:?}",
        d.issues
    );
    assert!(
        d.parts
            .iter()
            .filter(|part| part.role != "platform")
            .all(|part| !part.ready)
    );

    let sink = &mut p.rooms[0].runs[0].cabinets[0].sinks[0];
    sink.bowl_width = Some(l("40"));
    sink.bowl_front_back = Some(l("24"));
    sink.bowl_depth = Some(l("10"));
    let d = engine::calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sink.position" && i.severity == Severity::Error)
    );
    assert!(
        d.parts
            .iter()
            .filter(|part| part.role != "platform")
            .all(|part| !part.ready)
    );
}
