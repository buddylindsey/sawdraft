use sawdraft::{application::Session, defaults, layout, measure::Length, model::*};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn project() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].obstacles.clear();
    let mut run = Run::new("Finish base edges", RunKind::Wall);
    run.length = n("150");
    run.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(CabinetKind::Base, "Owner");
    c.id = "owner".into();
    c.offset = n("12");
    c.width = n("30");
    c.depth = n("24");
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    c.finish_panels = Some(CabinetFinishPanels {
        // This fixture isolates explicit kick faces; Auto is exercised in #86.
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::Cover,
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    });
    run.cabinets = vec![c];
    p.rooms[0].runs = vec![run];
    p.plywood_families.push(PlywoodFamily {
        id: "missing-variant".into(),
        name: "Incomplete finish".into(),
        variants: vec![],
        appearance: None,
    });
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: n("1/8"),
    });
    layout::materialize_platforms(&mut p);
    p
}
#[test]
fn missing_finish_keeps_base_supports_and_coverings_provisional() {
    let mut p = project();
    p.finish_panels.as_mut().unwrap().material = PlywoodChoice::FamilyId("missing-variant".into());
    let mut s = Session::new(p);
    let preview = s.preview_project(s.project().clone());
    assert!(preview.blocking_errors().is_empty());
    s.apply(preview).unwrap();
    let report = s.report_source();
    let parts = &report.design().parts;
    assert!(
        parts
            .iter()
            .any(|p| p.role == "kick-finish-panel" && p.material_id == "missing-variant")
    );
    assert!(
        parts
            .iter()
            .filter(|p| p.cabinet_id == "owner")
            .all(|p| !p.ready)
    );
}
#[test]
fn base_uses_owner_finish_override_and_span_structural_profile() {
    let mut p = project();
    p.finish_panels.as_mut().unwrap().material = PlywoodChoice::FamilyId("missing-variant".into());
    let c = p.cabinet_mut("owner").unwrap();
    let settings = c.finish_panels.as_mut().unwrap();
    settings.material = Some(PlywoodChoice::MaterialId("ply14".into()));
    settings.trim_allowance = Some(n("1/16"));
    let span = &mut p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0];
    span.width = n("28");
    span.offset = n("13");
    span.depth = n("23");
    let mut profile = p.profiles[0].clone();
    profile.case_material = "ply14".into();
    span.profile_override = Some(profile);
    let mut s = Session::new(p);
    s.apply(s.preview_project(s.project().clone())).unwrap();
    let r = s.report_source();
    let front = r
        .design()
        .parts
        .iter()
        .find(|p| p.role == "kick-finish-panel")
        .unwrap();
    assert_eq!(front.material_id, "ply14");
    assert_eq!(front.finished_length, n("28"));
    assert_eq!(front.length, n("28 1/8"));
    assert_eq!(front.origin, [n("1"), n("18 3/4"), -n("4")]);
    let support = r
        .design()
        .parts
        .iter()
        .find(|p| p.name.contains("cross support"))
        .unwrap();
    assert_eq!(support.finished_length, n("18 1/4"));
}
#[test]
fn return_collides_with_uncovered_neighbor_base_but_not_an_upper() {
    for upper in [false, true] {
        let mut p = project();
        let mut other = p.cabinet("owner").unwrap().2.clone();
        other.id = "neighbor".into();
        other.offset = n("42");
        other.finish_panels = Some(CabinetFinishPanels {
            enabled: Some(false),
            ..Default::default()
        });
        if upper {
            other.kind = CabinetKind::Upper;
            other.mount_height = n("50");
            other.height = n("30");
        }
        p.rooms[0].runs[0].cabinets.push(other);
        p.rooms[0].runs[0].platform_spans = None;
        layout::materialize_platforms(&mut p);
        let s = Session::new(p);
        let mut next = s.project().clone();
        next.cabinet_mut("owner")
            .unwrap()
            .finish_panels
            .as_mut()
            .unwrap()
            .base_faces
            .right = FinishFaceMode::Cover;
        let preview = s.preview_project(next);
        assert_eq!(
            preview.blocking_errors().is_empty(),
            upper,
            "{:?}",
            preview.blocking_errors()
        );
    }
}

#[test]
fn mirrored_island_return_obeys_finished_wall_bounds() {
    let mut p = project();
    let run = &mut p.rooms[0].runs[0];
    run.kind = RunKind::Island;
    run.cabinets[0].row = 1;
    run.cabinets[0].offset = Length::ZERO;
    run.platform_spans = None;
    layout::materialize_platforms(&mut p);
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    next.cabinet_mut("owner")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .base_faces
        .left = FinishFaceMode::Cover;
    let rejected = session.preview_project(next);
    assert!(!rejected.blocking_errors().is_empty());
    assert!(session.apply(rejected).is_err());
    let mut next = session.project().clone();
    next.cabinet_mut("owner")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .base_faces
        .right = FinishFaceMode::Cover;
    session.apply(session.preview_project(next)).unwrap();
    let source = session.report_source();
    let (_, run, c) = source.project().cabinet("owner").unwrap();
    let envelope = sawdraft::placement::envelope(source.project(), run, c);
    assert_eq!(envelope.x, n("119 3/4"));
    assert_eq!(envelope.width, n("30 1/4"));
}

#[test]
fn edited_span_depth_uses_owner_coordinates_for_low_obstacle_fit() {
    for (y, blocked) in [
        ("4 1/2", false),
        ("5 1/8", true),
        ("23 1/2", true),
        ("24", false),
    ] {
        let mut p = project();
        p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0].depth = n("23");
        check_low_return_obstacle(p, "42 1/8", y, blocked, false);
    }
}

#[test]
fn mirrored_base_with_back_panel_uses_owner_origin_for_low_obstacle_fit() {
    for (y, blocked) in [
        ("2 1/4", false),
        ("2 3/4", true),
        ("21 1/2", true),
        ("21 3/4", false),
    ] {
        let mut p = project();
        let run = &mut p.rooms[0].runs[0];
        run.kind = RunKind::Island;
        run.row_gap = n("2");
        run.cabinets[0].row = 1;
        run.cabinets[0].surfaces.back = Surface::PlainPanel;
        run.cabinets[0].surfaces.panel_material = Some("ply34".into());
        run.platform_spans = None;
        layout::materialize_platforms(&mut p);
        p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0].depth = n("23");
        check_low_return_obstacle(p, "107 7/8", y, blocked, true);
    }
}

fn check_low_return_obstacle(mut p: Project, x: &str, y: &str, blocked: bool, mirrored: bool) {
    p.rooms[0].runs[0].x = Length::ZERO;
    p.rooms[0].runs[0].y = Length::ZERO;
    p.cabinet_mut("owner")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .base_faces
        .right = FinishFaceMode::Cover;
    let mut session = Session::new(p);
    session
        .apply(session.preview_project(session.project().clone()))
        .unwrap();
    let before = session.report_source();
    let return_part = before
        .design()
        .parts
        .iter()
        .find(|p| p.name == "kick finish right")
        .unwrap();
    // Rear-origin fitted return is [0, 18 3/4]. The front cap ends at 19.
    // Row 0 reverses this about owner depth 24, giving assembly [5, 24].
    // Row 1 adds gap 2 + existing back panel 3/4, giving [2 3/4, 21 3/4].
    assert_eq!(return_part.origin[1], Length::ZERO);
    assert_eq!(return_part.finished_length, n("18 3/4"));
    if mirrored {
        let (_, run, owner) = before.project().cabinet("owner").unwrap();
        assert_eq!(
            sawdraft::placement::body_origin(before.project(), run, owner)[1],
            n("2 3/4")
        );
    }
    let mut next = session.project().clone();
    let run_id = next.rooms[0].runs[0].id.clone();
    next.rooms[0].obstacles.push(Obstacle {
        id: "low-obstacle".into(),
        name: "Low return obstruction".into(),
        kind: ObstacleKind::Plumbing,
        wall_face: Some(WallFace {
            run_id,
            row: u8::from(mirrored),
        }),
        x: n(x),
        y: n(y),
        z: n("1"),
        width: n("1/16"),
        depth: n("1/8"),
        height: n("1"),
        clearance: Length::ZERO,
    });
    let preview = session.preview_project(next);
    assert_eq!(
        !preview.blocking_errors().is_empty(),
        blocked,
        "y={y}: {:?}",
        preview.blocking_errors()
    );
    if blocked {
        assert!(session.apply(preview).is_err());
        assert_eq!(session.project(), before.project());
        assert_eq!(
            session.report_source().design().parts,
            before.design().parts
        );
    } else {
        session.apply(preview).unwrap();
        assert_eq!(
            session.report_source().design().parts,
            before.design().parts
        );
    }
}
