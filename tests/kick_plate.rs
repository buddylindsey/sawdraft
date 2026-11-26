use cabinet_designer::{
    application::{self, Session},
    defaults, engine,
    model::*,
    persistence, placement,
};
fn project() -> Project {
    let mut p = defaults::empty_project();
    let mut run = Run::new("Straight run", RunKind::Wall);
    run.length = l("100");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("first", "0"), ("second", "30")] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.offset = l(offset);
        c.width = l("30");
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p
}
use cabinet_designer::measure::Length;
#[test]
fn adjacent_cabinets_have_independent_bases_and_scopes() {
    let p = project();
    let d = engine::calculate(&p);
    let first: Vec<_> = d
        .parts
        .iter()
        .filter(|part| part.role == "platform" && part.cabinet_id == "first")
        .collect();
    let second: Vec<_> = d
        .parts
        .iter()
        .filter(|part| part.role == "platform" && part.cabinet_id == "second")
        .collect();
    assert!(!first.is_empty());
    assert_eq!(first.len(), second.len());
    assert!(
        first
            .iter()
            .chain(&second)
            .all(|part| part.shared_with.is_empty())
    );
    assert!(first.iter().all(|part| part.length <= l("30")));
    let (_, scoped) = application::scoped_export(&p, &d, "cabinet", "second").unwrap();
    assert!(scoped.parts.iter().all(|part| part.cabinet_id == "second"));
    let mut session = Session::new(p.clone());
    let next = cabinet_designer::layout::delete_cabinet(&p, "first").unwrap();
    session.apply(session.preview_project(next)).unwrap();
    assert_eq!(
        session.project().cabinet("second").unwrap().2.offset,
        l("30")
    );
    for part in second {
        let after = session
            .design()
            .parts
            .iter()
            .find(|v| v.id == part.id)
            .unwrap();
        assert_eq!(
            application::part_fingerprint(part),
            application::part_fingerprint(after)
        );
        assert_eq!(part.origin, after.origin);
        assert_eq!(part.cabinet_id, after.cabinet_id);
    }
    session.undo();
    assert!(session.project().cabinet("first").is_some());
}
#[test]
fn base_settings_and_legacy_migration_preserve_neighbor_identity() {
    let mut p = project();
    cabinet_designer::layout::materialize_platforms(&mut p);
    let run = &mut p.rooms[0].runs[0];
    let bases = run.platform_spans.as_mut().unwrap();
    assert_eq!(bases.len(), 2);
    bases[0].platform.height = l("5");
    assert_eq!(placement::base_height(run, &run.cabinets[0]), l("5"));
    assert_eq!(placement::base_height(run, &run.cabinets[1]), l("4"));
    let saved = serde_json::to_string(&p).unwrap();
    assert_eq!(p, persistence::parse_project(&saved).unwrap());
    let old = std::fs::read_to_string("examples/three-drawer.cabinet.json").unwrap();
    let legacy = persistence::parse_project(&old).unwrap();
    assert_eq!(legacy.format_version, 9);
    assert!(
        legacy
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .filter_map(|r| r.platform_spans.as_ref())
            .flatten()
            .all(|s| s.members.len() == 1)
    );
}
