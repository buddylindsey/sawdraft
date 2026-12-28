use sawdraft::{
    application::{
        FinishCoverageFace as Face, FinishCoverageTarget as Target, PurchaseBasis, Session,
    },
    defaults,
    measure::Length,
    model::*,
};

fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Coverage", RunKind::Wall);
    run.id = "wall".into();
    run.x = Length::ZERO;
    run.y = Length::ZERO;
    run.length = n("144");
    run.platform.enabled = false;
    let mut c = Cabinet::preset(CabinetKind::Upper, "Target");
    c.id = "a".into();
    c.offset = n("12");
    c.width = n("30");
    c.height = n("30");
    c.depth = n("24 3/4");
    c.mount_height = Length::ZERO;
    run.cabinets = vec![c];
    p.rooms[0].runs = vec![run];
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    p
}
fn recommended(session: &Session, id: &str, face: Face) -> bool {
    session
        .report_source()
        .finish_coverage_suggestions()
        .iter()
        .find(|s| s.cabinet_id == id && s.target == Target::Cabinet && s.face == face)
        .unwrap()
        .recommended
}

#[test]
fn site_union_covers_both_dimensions_without_filling_a_hole_or_a_slit() {
    let mut p = fixture();
    // A 24-deep by 30-high side covered by four independent measured tiles.
    for (i, (y, z)) in [
        ("3/4", "0"),
        ("12 3/4", "0"),
        ("3/4", "15"),
        ("12 3/4", "15"),
    ]
    .into_iter()
    .enumerate()
    {
        p.rooms[0].obstacles.push(Obstacle {
            id: format!("tile-{i}"),
            name: "Measured blocker".into(),
            kind: ObstacleKind::Plumbing,
            wall_face: Some(WallFace {
                run_id: "wall".into(),
                row: 0,
            }),
            x: n("42"),
            y: n(y),
            z: n(z),
            width: n("1"),
            depth: n("12"),
            height: n("15"),
            clearance: Length::ZERO,
        });
    }
    assert!(!recommended(&Session::new(p.clone()), "a", Face::Right));
    let mut hole = p.clone();
    hole.rooms[0].obstacles[3].y = n("3/4"); // Duplicate a tile, leaving a hole.
    assert!(recommended(&Session::new(hole), "a", Face::Right));
    p.rooms[0].obstacles[3].y = n("12 49/64");
    assert!(recommended(&Session::new(p), "a", Face::Right));
}

#[test]
fn scoped_queries_keep_contact_with_unselected_neighbors() {
    let mut p = fixture();
    let mut b = p.rooms[0].runs[0].cabinets[0].clone();
    b.id = "b".into();
    b.offset = n("42");
    p.rooms[0].runs[0].cabinets.push(b);
    let s = Session::new(p);
    let whole = s.report_source();
    for basis in [
        PurchaseBasis::IndependentScope,
        PurchaseBasis::CombinedAllocation,
    ] {
        let scoped = whole.with_scope("cabinet", "a", "Target", basis).unwrap();
        let rows = scoped.finish_coverage_suggestions();
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|r| r.cabinet_id == "a"));
        assert!(
            !rows
                .iter()
                .find(|r| r.face == Face::Right)
                .unwrap()
                .recommended
        );
        assert!(!scoped.calculations_ready());
    }
    assert!(!whole.calculations_ready());
}

#[test]
fn opposing_island_sides_mirror_face_names_and_asymmetric_case_insets() {
    let mut p = fixture();
    let run = &mut p.rooms[0].runs[0];
    run.kind = RunKind::Island;
    run.cabinets[0].kind = CabinetKind::Base;
    let mut b = run.cabinets[0].clone();
    b.id = "b".into();
    b.row = 1;
    b.offset = n("102"); // Room-local X=[12,42].
    let mut c = b.clone();
    c.id = "c".into();
    c.offset = n("72"); // Room-local X=[42,72].
    run.cabinets.extend([b, c]);
    let s = Session::new(p.clone());
    assert!(!recommended(&s, "b", Face::Left));
    assert!(!recommended(&s, "c", Face::Right));
    assert!(recommended(&s, "b", Face::Right));
    let mut inset = p.profiles[0].clone();
    inset.case_inset_left = n("1/4");
    p.rooms[0].runs[0].cabinets[1].profile_override = Some(inset);
    let s = Session::new(p);
    assert!(recommended(&s, "c", Face::Right));
    assert!(recommended(&s, "a", Face::Back));
}
