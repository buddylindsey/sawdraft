use cabinet_designer::{application::Session, defaults, measure::Length, model::*, planning};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> (Project, Cabinet) {
    let p = defaults::empty_project();
    let mut c = Cabinet::preset(CabinetKind::Base, "Existing sink base");
    c.id = "base".into();
    c.width = n("36");
    c.depth = n("24");
    let mut s = defaults::example_sink(n("40"), n("48"));
    s.center_x = n("18");
    s.center_y = n("12");
    s.depth = n("32");
    s.bowl_front_back = Some(n("30"));
    c.sinks.push(s);
    (p, c)
}
#[test]
fn exact_depth_and_centers_are_available_headlessly_without_source_mutation() {
    let (mut p, c) = fixture();
    let before = c.clone();
    let source = p.clone();
    let proposal = planning::propose_sink_size(&p, &c).unwrap();
    assert_eq!(proposal.cabinet.width, n("48"));
    assert_eq!(proposal.cabinet.depth, n("32 3/4"));
    assert_eq!(proposal.cabinet.sinks[0].center_x, n("24"));
    assert_eq!(proposal.cabinet.sinks[0].center_y, n("16 1/2"));
    assert_eq!(proposal.cabinet.sinks[0].id, c.sinks[0].id);
    assert!(proposal.explanation[0].contains("16 1/2 in"));
    assert_eq!(c, before);
    assert_eq!(p, source);
    let mut run = Run::new("Wall", RunKind::Wall);
    run.length = n("120");
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    let mut session = Session::new(p);
    let before = session.project().clone();
    let mut candidate = before.clone();
    *candidate.cabinet_mut("base").unwrap() = proposal.cabinet;
    let preview = session.preview_project(candidate);
    assert!(
        session.validate_change(&preview).is_err(),
        "The intentionally colliding drawer/sink arrangement must stay blocked"
    );
    assert!(session.apply(preview).is_err());
    assert_eq!(session.project(), &before);
}
#[test]
fn custom_positions_multiple_sinks_and_grow_only_dimensions_keep_existing_semantics() {
    let (p, mut c) = fixture();
    c.width = n("72");
    c.depth = n("40");
    c.sinks[0].center_x = n("25");
    c.sinks[0].center_y = n("18");
    let proposal = planning::propose_sink_size(&p, &c).unwrap();
    assert_eq!(proposal.cabinet.width, n("72"));
    assert_eq!(proposal.cabinet.depth, n("40"));
    assert_eq!(proposal.cabinet.sinks[0].center_x, n("25"));
    assert_eq!(proposal.cabinet.sinks[0].center_y, n("18"));
    let template = c.sinks[0].clone();
    planning::add_sink(&mut c, template);
    planning::distribute_sinks(&mut c);
    let proposal = planning::propose_sink_size(&p, &c).unwrap();
    assert_eq!(proposal.cabinet.sinks.len(), 2);
    assert_eq!(
        proposal.cabinet.sinks[0].center_x,
        proposal.cabinet.width / 4
    );
    assert_eq!(
        proposal.cabinet.sinks[1].center_x,
        proposal.cabinet.width * 3 / 4
    );
    assert_eq!(proposal.cabinet.sinks[0].center_y, c.sinks[0].center_y);
    c.kind = CabinetKind::Tall;
    assert!(planning::propose_sink_size(&p, &c).is_ok());
}
#[test]
fn missing_data_is_explicit_and_fractional_profile_values_stay_exact() {
    let (mut p, c) = fixture();
    for input in 0..5 {
        let mut c = c.clone();
        match input {
            0 => c.sinks.clear(),
            1 => c.sinks[0].minimum_cabinet = None,
            2 => c.sinks[0].bowl_width = None,
            3 => c.sinks[0].bowl_depth = None,
            _ => c.profile_id = "missing".into(),
        };
        assert!(planning::propose_sink_size(&p, &c).is_err());
    }
    p.profiles[0].back_setback = n("5/8");
    let proposal = planning::propose_sink_size(&p, &c).unwrap();
    assert_eq!(proposal.cabinet.depth, n("32 5/8"));
    assert_eq!(proposal.cabinet.sinks[0].center_y, n("16 3/8"));
}

#[test]
fn a_valid_shared_proposal_uses_normal_apply_and_undo_without_overwriting_site_facts() {
    let (mut p, mut c) = fixture();
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    let sink = &mut c.sinks[0];
    sink.width = n("16");
    sink.depth = n("12");
    sink.bowl_width = Some(n("8"));
    sink.bowl_front_back = Some(n("8"));
    sink.bowl_depth = Some(n("6"));
    sink.mount = SinkMount::DropIn;
    let mut run = Run::new("Wall", RunKind::Wall);
    run.length = n("120");
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    let mut session = Session::new(p);
    let before = session.project().clone();
    let c = session.project().cabinet("base").unwrap().2;
    let proposal = planning::propose_sink_size(session.project(), c).unwrap();
    let mut candidate = before.clone();
    *candidate.cabinet_mut("base").unwrap() = proposal.cabinet;
    session.apply(session.preview_project(candidate)).unwrap();
    assert_eq!(session.project().cabinet("base").unwrap().2.width, n("48"));
    let current = &session.project().cabinet("base").unwrap().2.sinks[0];
    let old = &before.cabinet("base").unwrap().2.sinks[0];
    assert_eq!(current.id, old.id);
    assert_eq!(current.plumbing, old.plumbing);
    assert_eq!(current.source, old.source);
    assert!(session.undo());
    let mut restored = session.project().clone();
    restored.revision = before.revision;
    assert_eq!(restored, before);
}
