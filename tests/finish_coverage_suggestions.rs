//! #79: structural exposure through the Session-derived, lazy project view.
//!
//! New public interface: ReportSource::finish_coverage_suggestions() returns a
//! serializable sequence of {cabinet_id, target, face, recommended, reason}.
//! target is "cabinet" or "kick"; recommended describes covering the ENTIRE
//! rectangular face, independently of saved enablement and explicit face modes.
//! reason is a nonempty user-facing explanation (wording is deliberately free).
use sawdraft::{
    appliances,
    application::{ReportSource, Session},
    defaults, layout,
    measure::Length,
    model::*,
};
use serde_json::Value;

fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn cabinet(id: &str, x: &str, z: &str, h: &str) -> Cabinet {
    let mut c = Cabinet::preset(CabinetKind::Upper, id);
    c.id = id.into();
    c.offset = n(x);
    c.mount_height = n(z);
    c.width = n("30");
    c.height = n(h);
    // Nominal depth includes the 3/4 frame. Structural side depth is 24.
    c.depth = n("24 3/4");
    c
}

fn project(cabinets: Vec<Cabinet>) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("300");
    p.rooms[0].obstacles.clear();
    p.rooms[0].runs.clear();
    let mut r = Run::new("Coverage wall", RunKind::Wall);
    r.id = "wall".into();
    r.x = Length::ZERO;
    r.y = Length::ZERO;
    r.length = n("144");
    r.fitting_allowance = Length::ZERO;
    r.auto_upper_height = false;
    r.cabinets = cabinets;
    p.rooms[0].runs.push(r);
    // Pin independently known structural faces, rather than inheriting defaults.
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    assert_eq!(p.material("poplar").unwrap().thickness, n("3/4"));
    p
}

fn suggestions(source: &ReportSource) -> Value {
    serde_json::to_value(source.finish_coverage_suggestions()).unwrap()
}

fn check(rows: &Value, id: &str, target: &str, face: &str, expected: bool) {
    let matches: Vec<_> = rows
        .as_array()
        .expect("suggestions are face records")
        .iter()
        .filter(|r| r["cabinet_id"] == id && r["target"] == target && r["face"] == face)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "one suggestion for {id}/{target}/{face}: {rows}"
    );
    assert_eq!(
        matches[0]["recommended"], expected,
        "{id}/{target}/{face}: {rows}"
    );
    assert!(
        matches[0]["reason"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty()),
        "a coverage suggestion must explain exposure: {rows}"
    );
}

fn query(p: Project) -> Value {
    let s = Session::new(p);
    let view = s.report_source();
    assert!(!view.calculations_ready());
    let result = suggestions(&view);
    assert!(
        !view.calculations_ready(),
        "coverage must not start cutting optimization"
    );
    result
}

#[test]
fn exact_contact_hides_only_fully_obscured_structural_sides() {
    let a = cabinet("a", "12", "0", "30");
    let b = cabinet("b", "42", "0", "30");
    let p = project(vec![a, b]);
    let rows = query(p.clone());
    check(&rows, "a", "cabinet", "right", false);
    check(&rows, "b", "cabinet", "left", false);
    check(&rows, "a", "cabinet", "left", true);
    check(&rows, "b", "cabinet", "right", true);
    // The wall has no represented rear blocker and implies no perpendicular end wall.
    check(&rows, "a", "cabinet", "back", true);
    for case in ["shorter", "shallower", "gap", "above", "inset"] {
        let mut next = p.clone();
        let b = &mut next.rooms[0].runs[0].cabinets[1];
        match case {
            "shorter" => b.height = n("29 63/64"),
            "shallower" => b.depth = n("24 47/64"),
            "gap" => b.offset = n("42 1/64"),
            "above" => b.mount_height = n("30"),
            "inset" => {
                let mut profile = next.profiles[0].clone();
                profile.case_inset_left = n("1/4");
                b.profile_override = Some(profile);
            }
            _ => unreachable!(),
        }
        check(&query(next), "a", "cabinet", "right", true);
    }
    let mut end = p.clone();
    end.rooms[0].runs[0].cabinets.truncate(1);
    end.rooms[0].runs[0].cabinets[0].offset = Length::ZERO;
    check(&query(end), "a", "cabinet", "left", true);
    // Legacy finish sheets must not turn a real 1/4 body gap into contact.
    let mut skins = p;
    skins.rooms[0].runs[0].cabinets[1].offset = n("42 1/4");
    skins.rooms[0].runs[0].cabinets[0].surfaces.right = Surface::PlainPanel;
    skins.rooms[0].runs[0].cabinets[0].surfaces.panel_material = Some("ply14".into());
    check(&query(skins), "a", "cabinet", "right", true);
}

#[test]
fn collective_coverage_uses_exact_union_instead_of_single_neighbor_or_area_sum() {
    // Target: 24 deep x 30 high. Two 24-deep boxes cover [0,12] and [12,30].
    let p = project(vec![
        cabinet("a", "12", "0", "30"),
        cabinet("low", "42", "0", "12"),
        cabinet("high", "42", "12", "18"),
    ]);
    check(&query(p.clone()), "a", "cabinet", "right", false);
    let mut slit = p.clone();
    slit.rooms[0].runs[0].cabinets[2].mount_height = n("12 1/64");
    slit.rooms[0].runs[0].cabinets[2].height = n("17 63/64");
    check(&query(slit), "a", "cabinet", "right", true);
    // Overlapping projections total 24*30 square inches, but union is only 24*15.
    // Read-only exposure must handle incomplete/conflicting layouts conservatively.
    let mut overlap = p;
    for c in &mut overlap.rooms[0].runs[0].cabinets[1..] {
        c.mount_height = Length::ZERO;
        c.height = n("15");
    }
    check(&query(overlap), "a", "cabinet", "right", true);
}

#[test]
fn appliances_and_other_independent_walls_never_hide_a_cabinet_face() {
    for kind in [ApplianceKind::Dishwasher, ApplianceKind::Refrigerator] {
        let mut p = project(vec![cabinet("a", "12", "0", "30")]);
        let r = &mut p.rooms[0].runs[0];
        let mut appliance = appliances::preset(kind, r, 0, n("42"));
        appliance.width = n("30");
        appliance.height = n("84");
        appliance.depth = n("30");
        appliance.mount_height = Length::ZERO;
        r.appliance_openings.push(appliance);
        check(&query(p), "a", "cabinet", "right", true);
    }
    let mut p = project(vec![cabinet("a", "12", "0", "30")]);
    let mut other = p.rooms[0].runs[0].clone();
    other.id = "independent".into();
    other.cabinets = vec![cabinet("other", "42", "0", "30")];
    p.rooms[0].runs.push(other);
    let rows = query(p);
    check(&rows, "a", "cabinet", "right", true);
    check(&rows, "other", "cabinet", "left", true);
}

#[test]
fn opposing_island_rows_and_owned_site_blockers_use_real_oriented_contact() {
    let mut a = cabinet("a", "12", "0", "30");
    a.kind = CabinetKind::Base;
    let mut b = a.clone();
    b.id = "opposite".into();
    b.row = 1;
    // Mirrored row-1 X: 144 - 102 - 30 = 12. Backs meet at Y=24 3/4.
    b.offset = n("102");
    let mut p = project(vec![a, b]);
    p.rooms[0].runs[0].kind = RunKind::Island;
    p.rooms[0].runs[0].platform.enabled = false;
    let rows = query(p.clone());
    check(&rows, "a", "cabinet", "back", false);
    check(&rows, "opposite", "cabinet", "back", false);
    check(&rows, "a", "cabinet", "left", true);
    check(&rows, "opposite", "cabinet", "right", true);
    let mut skins = p.clone();
    skins.rooms[0].runs[0].cabinets[0].surfaces.back = Surface::PlainPanel;
    skins.rooms[0].runs[0].cabinets[0].surfaces.panel_material = Some("ply14".into());
    check(&query(skins), "a", "cabinet", "back", false);
    for case in ["gap", "unmirrored", "shorter"] {
        let mut changed = p.clone();
        let r = &mut changed.rooms[0].runs[0];
        match case {
            "gap" => r.row_gap = n("1/64"),
            "unmirrored" => r.cabinets[1].offset = n("12"),
            "shorter" => r.cabinets[1].height = n("29"),
            _ => unreachable!(),
        }
        check(&query(changed), "a", "cabinet", "back", true);
    }
    let mut site = project(vec![cabinet("a", "12", "0", "30")]);
    let r = &mut site.rooms[0].runs[0];
    r.x = n("100");
    r.y = n("50");
    r.rotation = 90;
    // Local blocker X=[42,43], Y=[3/4,24 3/4], Z=[0,30].
    // Exact quarter-turn gives room X=[75 1/4,99 1/4], Y=[92,93].
    site.rooms[0].obstacles.push(Obstacle {
        id: "site-column".into(),
        name: "Measured plumbing chase".into(),
        kind: ObstacleKind::Plumbing,
        wall_face: Some(WallFace {
            run_id: "wall".into(),
            row: 0,
        }),
        x: n("75 1/4"),
        y: n("92"),
        z: Length::ZERO,
        width: n("24"),
        depth: n("1"),
        height: n("30"),
        clearance: Length::ZERO,
    });
    check(&query(site.clone()), "a", "cabinet", "right", false);
    for case in ["gap_with_clearance", "partial", "other_owner"] {
        let mut changed = site.clone();
        let obstacle = &mut changed.rooms[0].obstacles[0];
        match case {
            "gap_with_clearance" => {
                obstacle.y = n("92 1/64");
                obstacle.clearance = n("1");
            }
            "partial" => obstacle.height = n("29"),
            "other_owner" => {
                obstacle.wall_face.as_mut().unwrap().run_id = "other-wall".into();
                let mut other = changed.rooms[0].runs[0].clone();
                other.id = "other-wall".into();
                other.cabinets.clear();
                changed.rooms[0].runs.push(other);
            }
            _ => unreachable!(),
        }
        check(&query(changed), "a", "cabinet", "right", true);
    }
}

#[test]
fn kick_faces_are_separate_and_queries_preserve_saved_intent_history_and_lazy_reports() {
    let mut a = cabinet("a", "12", "0", "34");
    a.kind = CabinetKind::Base;
    // A's carcass is Z=[4,34]. The adjacent upper covers it but not its kick.
    let mut p = project(vec![a, cabinet("upper", "42", "4", "30")]);
    layout::materialize_platforms(&mut p);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: n("1/8"),
    });
    p.rooms[0].runs[0].cabinets[0].finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::Cover,
            ..Default::default()
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::LeaveUncovered,
            ..Default::default()
        },
        ..Default::default()
    });
    let mut s = Session::new(p);
    for role in ["case-side", "platform"] {
        let part = s
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == "a" && p.ready && p.role == role)
            .unwrap()
            .id
            .clone();
        s.record_part_quantities(&part, 1, 1).unwrap();
    }
    for width in ["31", "30"] {
        let mut next = s.project().clone();
        next.cabinet_mut("a").unwrap().width = n(width);
        // Move the neighbor with the changed nominal edge.
        next.cabinet_mut("upper").unwrap().offset = n(width) + n("12");
        let preview = s.preview_project(next);
        assert!(
            preview.blocking_errors().is_empty(),
            "{:?}",
            preview.blocking_errors()
        );
        s.apply(preview).unwrap();
    }
    assert!(!s.project().progress.is_empty());
    assert!(!s.project().build_history.is_empty());
    let path = std::env::temp_dir().join(format!("coverage-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    let disk = std::fs::read(&path).unwrap();
    let before = s.project().clone();
    let design = serde_json::to_value(s.design()).unwrap();
    let undo_redo = (s.can_undo(), s.can_redo());
    let preview = s.preview_project(before.clone());
    let source = s.report_source();
    let key = source.key().clone();
    let first = suggestions(&source);
    check(&first, "a", "cabinet", "right", false);
    check(&first, "a", "cabinet", "left", true);
    for face in ["front", "left", "right", "back"] {
        check(&first, "a", "kick", face, true);
    }
    assert!(
        !first
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["cabinet_id"] == "upper" && r["target"] == "kick")
    );
    for _ in 0..4 {
        assert_eq!(suggestions(&source), first);
        assert_eq!(suggestions(&s.report_source()), first);
        assert!(!source.calculations_ready());
        assert_eq!(source.key(), &key);
        assert_eq!(s.project(), &before);
        assert_eq!(serde_json::to_value(s.design()).unwrap(), design);
        assert_eq!((s.can_undo(), s.can_redo()), undo_redo);
        assert!(s.preview_is_current(&preview));
        assert!(!s.dirty);
        assert_eq!(std::fs::read(&path).unwrap(), disk);
    }
    drop(s);
    std::fs::remove_file(path).unwrap();

    let mut a = cabinet("base-a", "12", "0", "34");
    a.kind = CabinetKind::Base;
    let mut b = a.clone();
    b.id = "base-b".into();
    b.offset = n("42");
    let mut p = project(vec![a, b]);
    layout::materialize_platforms(&mut p);
    // Even actual site contact across the kick-front plane must not suppress
    // the automatic front recommendation. Its plane is 4 behind the front datum.
    p.rooms[0].obstacles.push(Obstacle {
        id: "front-contact".into(),
        name: "Measured front contact".into(),
        kind: ObstacleKind::Plumbing,
        wall_face: Some(WallFace {
            run_id: "wall".into(),
            row: 0,
        }),
        x: n("12"),
        y: n("3"),
        z: Length::ZERO,
        width: n("30"),
        depth: n("1"),
        height: n("4"),
        clearance: Length::ZERO,
    });
    let rows = query(p.clone());
    for (id, shared_face) in [("base-a", "right"), ("base-b", "left")] {
        check(&rows, id, "cabinet", shared_face, false);
        check(&rows, id, "kick", shared_face, false);
        check(&rows, id, "kick", "front", true);
    }
    p.rooms[0].runs[0]
        .platform_spans
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|span| span.members == ["base-a"])
        .unwrap()
        .platform
        .enabled = false;
    let rows = query(p);
    assert!(
        !rows
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["cabinet_id"] == "base-a" && r["target"] == "kick")
    );
}
