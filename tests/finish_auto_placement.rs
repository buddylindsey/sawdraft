//! Auto exposure at proposed insertion positions and legacy obstacle ownership.
use sawdraft::{
    application::Session, defaults, layout, measure::Length, model::*, persistence, placement,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn cabinet(id: &str, x: &str, kind: CabinetKind) -> Cabinet {
    let mut c = Cabinet::preset(kind, id);
    c.id = id.into();
    c.offset = n(x);
    c.width = n("30");
    c.height = n(if kind == CabinetKind::Upper {
        "30"
    } else {
        "34"
    });
    c.depth = n("24 3/4");
    c.mount_height = n("54");
    c.mounting_fasteners = Some(4);
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.surfaces.back = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    c
}

fn fixture(cabinets: Vec<Cabinet>) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("400");
    p.rooms[0].depth = n("400");
    p.rooms[0].ceiling = n("108");
    p.rooms[0].obstacles.clear();
    let mut r = Run::new("Auto wall", RunKind::Wall);
    r.id = "wall".into();
    r.x = Length::ZERO;
    r.y = Length::ZERO;
    r.length = n("180");
    r.auto_upper_height = false;
    r.fitting_allowance = Length::ZERO;
    r.platform.height = n("4");
    r.platform.setback = n("4");
    r.cabinets = cabinets;
    p.rooms[0].runs = vec![r];
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    let mut stock = p.material("ply14").unwrap().clone();
    stock.id = "auto-quarter".into();
    stock.name = "Measured quarter-inch finish".into();
    stock.thickness = n("1/4");
    stock.rough_thickness = n("1/4");
    p.materials.push(stock);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("auto-quarter".into()),
        trim_allowance: n("1/8"),
    });
    layout::materialize_platforms(&mut p);
    p
}

fn modes(left: FinishFaceMode, right: FinishFaceMode) -> CabinetFinishPanels {
    CabinetFinishPanels {
        faces: FinishPanelFaces {
            left,
            right,
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::LeaveUncovered,
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    }
}

fn upper(id: &str, x: &str, left: FinishFaceMode, right: FinishFaceMode) -> Cabinet {
    let mut c = cabinet(id, x, CabinetKind::Upper);
    c.finish_panels = Some(modes(left, right));
    c
}
fn accept(s: &mut Session, p: Project) {
    let preview = s.preview_project(p);
    s.validate_change(&preview).unwrap();
    s.apply(preview).unwrap();
}
fn has_right(s: &Session) -> bool {
    s.report_source()
        .design()
        .parts
        .iter()
        .any(|p| p.id == "a/finish-right")
}

#[test]
fn legacy_solid_obstacle_auto_preparation_reopen_and_independent_ownership() {
    use FinishFaceMode::*;
    let mut p = fixture(vec![upper("a", "12", LeaveUncovered, Auto)]);
    p.rooms[0].obstacles.push(Obstacle {
        wall_face: None,
        id: "pipe".into(),
        name: "Measured plumbing".into(),
        kind: ObstacleKind::Plumbing,
        x: n("42"),
        y: n("3/4"),
        z: n("54"),
        width: n("1"),
        depth: n("24"),
        height: n("30"),
        clearance: Length::ZERO,
    });
    let mut s = Session::new(p);
    assert!(!has_right(&s));
    let prepared = s.project().clone();
    accept(&mut s, prepared);
    assert!(!has_right(&s));
    let dir = std::env::temp_dir().join(format!("auto-obstacle-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("source.json");
    s.save_as(&path).unwrap();
    let reopened = Session::open_copy_owned(&path, &dir.join("copy.json"), false).unwrap();
    assert!(!has_right(&reopened));
    assert_eq!(reopened.project().rooms, s.project().rooms);
    std::fs::remove_dir_all(dir).unwrap();
    let mut ambiguous = s.project().clone();
    let mut other = ambiguous.rooms[0].runs[0].clone();
    other.id = "independent".into();
    other.cabinets.clear();
    ambiguous.rooms[0].runs.push(other);
    assert!(placement::obstacle_owner(&ambiguous, &ambiguous.rooms[0].obstacles[0]).is_none());
    assert!(has_right(&Session::new(ambiguous.clone())));
    ambiguous.rooms[0].obstacles[0].wall_face = Some(WallFace {
        run_id: "wall".into(),
        row: 0,
    });
    assert!(!has_right(&Session::new(ambiguous)));
}

#[test]
fn insertion_resolves_contact_before_fitting_but_reserves_exposed_and_explicit_skins() {
    use FinishFaceMode::*;
    for (right_neighbor, left_mode, width, offset) in [
        (true, Auto, "30", "30"),
        (false, Auto, "29 3/4", "30"),
        (true, Cover, "29 3/4", "30 1/4"),
    ] {
        let mut cabinets = vec![upper("left", "0", LeaveUncovered, LeaveUncovered)];
        if right_neighbor {
            cabinets.push(upper("right", "60", LeaveUncovered, LeaveUncovered));
        }
        let mut p = fixture(cabinets);
        p.rooms[0].runs[0].length = n(if right_neighbor { "90" } else { "60" });
        let mut s = Session::new(p);
        let gap = layout::gaps(s.project(), "wall", 0, n("54"), n("30"))
            .into_iter()
            .find(|g| g.start == n("30"))
            .unwrap();
        let incoming = upper("new", "30", left_mode, Auto);
        if right_neighbor && left_mode == Auto {
            let direct = layout::place_in_gap(
                s.project(),
                &gap,
                &layout::GapItem::cabinet(incoming.clone()),
            )
            .unwrap();
            let preview = s.preview_project(direct);
            s.validate_change(&preview).unwrap();
        }
        let fitted = layout::fit_cabinet_to_gap(s.project(), &gap, &incoming).unwrap();
        assert_eq!(fitted.width, n(width));
        assert_eq!(fitted.offset, n(offset));
        let placed =
            layout::place_in_gap(s.project(), &gap, &layout::GapItem::cabinet(fitted)).unwrap();
        accept(&mut s, placed);
        let report = s.report_source();
        let has = |face: &str| {
            report
                .design()
                .parts
                .iter()
                .any(|p| p.id == format!("new/finish-{face}"))
        };
        assert_eq!(has("left"), left_mode == Cover);
        assert_eq!(has("right"), !right_neighbor);
    }
}

#[test]
fn duplicate_uses_exact_contacting_gap_without_resizing() {
    use FinishFaceMode::*;
    let mut p = fixture(vec![
        upper("a", "0", LeaveUncovered, LeaveUncovered),
        upper("b", "60", LeaveUncovered, LeaveUncovered),
        upper("source", "90", Auto, LeaveUncovered),
    ]);
    p.rooms[0].runs[0].length = n("120");
    let mut s = Session::new(p);
    let (preview, ids) = s.preview_duplicate_cabinets(&["source".into()]).unwrap();
    let c = preview.project().cabinet(&ids[0]).unwrap().2;
    assert_eq!(c.offset, n("30"));
    assert_eq!(c.width, n("30"));
    s.apply(preview).unwrap();
    assert!(
        !s.report_source()
            .design()
            .parts
            .iter()
            .any(|p| p.id == format!("{}/finish-left", ids[0]))
    );
}

#[test]
fn import_resolves_contact_and_genuine_exposure_before_offsetting() {
    use FinishFaceMode::*;
    let source = Session::new(fixture(vec![upper("source", "12", Auto, LeaveUncovered)]));
    let doc = persistence::cabinet_document(source.project(), "source").unwrap();
    for (neighbor_depth, offset) in [("24 3/4", "30"), ("18", "30 1/4")] {
        let mut c = upper("existing", "0", LeaveUncovered, LeaveUncovered);
        c.depth = n(neighbor_depth);
        let mut p = fixture(vec![c]);
        p.rooms[0].runs[0].length = n("61");
        let mut s = Session::new(p);
        let room = s.project().rooms[0].id.clone();
        let preview = s
            .preview_import(&serde_json::to_string(&doc).unwrap(), &room, "wall")
            .unwrap();
        let incoming = preview.project().rooms[0].runs[0].cabinets.last().unwrap();
        assert_eq!(incoming.offset, n(offset));
        assert_eq!(incoming.width, n("30"));
        let id = incoming.id.clone();
        s.validate_change(&preview).unwrap();
        s.apply(preview).unwrap();
        assert_eq!(
            s.report_source()
                .design()
                .parts
                .iter()
                .any(|p| p.id == format!("{id}/finish-left")),
            neighbor_depth == "18"
        );
    }
}

#[test]
fn legacy_obstacle_ownership_keeps_front_and_back_depths_with_auto_enabled() {
    use FinishFaceMode::*;
    for row in [0, 1] {
        let mut front = cabinet("front", "12", CabinetKind::Base);
        front.mount_height = Length::ZERO;
        front.surfaces.back = Surface::PlainPanel;
        front.finish_panels = Some(modes(Auto, Auto));
        let mut rear = front.clone();
        rear.id = "rear".into();
        rear.row = 1;
        let mut p = fixture(vec![front, rear]);
        p.rooms[0].runs[0].kind = RunKind::Island;
        p.rooms[0].runs[0].row_gap = n("10");
        p.finish_panels.as_mut().unwrap().enabled = false;
        // Use the existing legacy envelope as the ownership baseline. Place the
        // obstruction outside the nominal box but inside its applied back/front.
        let run = &p.rooms[0].runs[0];
        let c = &run.cabinets[usize::from(row)];
        let envelope = placement::envelope(&p, run, c);
        for y in [
            envelope.y + n("1/8"),
            envelope.y + envelope.depth - n("1/4"),
        ] {
            let mut draft = p.clone();
            draft.rooms[0].obstacles.push(Obstacle {
                wall_face: None,
                id: "legacy-window".into(),
                name: "Legacy projected window".into(),
                kind: ObstacleKind::Window,
                x: n("60"),
                y,
                z: n("10"),
                width: n("10"),
                depth: n("1/8"),
                height: n("10"),
                clearance: Length::ZERO,
            });
            for enabled in [false, true] {
                draft.finish_panels.as_mut().unwrap().enabled = enabled;
                assert_eq!(
                    placement::obstacle_owner(&draft, &draft.rooms[0].obstacles[0]),
                    Some(WallFace {
                        run_id: "wall".into(),
                        row
                    }),
                    "row {row}, enabled {enabled}, y {}",
                    y.display()
                );
                // Preparation must terminate and retain the measured record.
                let session = Session::new(draft.clone());
                assert_eq!(
                    session.project().rooms[0].obstacles,
                    draft.rooms[0].obstacles
                );
            }
        }
    }
}

#[test]
fn fitting_resolves_auto_after_scribe_shifts_structural_contact() {
    use FinishFaceMode::*;
    let mut p = fixture(vec![
        upper("left", "0", LeaveUncovered, LeaveUncovered),
        upper("right", "60", LeaveUncovered, LeaveUncovered),
    ]);
    p.rooms[0].runs[0].length = n("90");
    let mut s = Session::new(p);
    let gap = layout::gaps(s.project(), "wall", 0, n("54"), n("30"))
        .into_iter()
        .find(|g| g.start == n("30") && g.end == n("60"))
        .unwrap();
    let mut incoming = upper("new", "30", Auto, Auto);
    incoming.scribe_left = n("1/2");
    let fitted = layout::fit_cabinet_to_gap(s.project(), &gap, &incoming).unwrap();
    assert_eq!(fitted.offset, n("30 3/4"));
    assert_eq!(fitted.width, n("29 1/4"));
    assert_eq!(fitted.scribe_left, n("1/2"));
    let placed =
        layout::place_in_gap(s.project(), &gap, &layout::GapItem::cabinet(fitted)).unwrap();
    accept(&mut s, placed);
    let report = s.report_source();
    assert!(
        report
            .design()
            .parts
            .iter()
            .any(|p| p.id == "new/finish-left")
    );
    assert!(
        !report
            .design()
            .parts
            .iter()
            .any(|p| p.id == "new/finish-right")
    );
    assert_eq!(
        report.project().cabinet("new").unwrap().2.offset,
        n("30 3/4")
    );
}

#[test]
fn import_resolves_both_facing_auto_skins_and_retains_explicit_cover() {
    use FinishFaceMode::*;
    for (existing_mode, incoming_mode, length, offset, covered) in [
        (Auto, Auto, "60", "30", false),
        (Cover, Auto, "60 1/2", "30 1/2", true),
        (Auto, Cover, "60 1/2", "30 1/2", true),
    ] {
        let source = Session::new(fixture(vec![upper(
            "source",
            "12",
            incoming_mode,
            LeaveUncovered,
        )]));
        let doc = persistence::cabinet_document(source.project(), "source").unwrap();
        let mut p = fixture(vec![upper("existing", "0", LeaveUncovered, existing_mode)]);
        p.rooms[0].runs[0].length = n(length);
        let mut s = Session::new(p);
        let existing = s.project().cabinet("existing").unwrap().2.clone();
        assert!(
            s.report_source()
                .design()
                .parts
                .iter()
                .any(|p| p.id == "existing/finish-right")
        );
        let room = s.project().rooms[0].id.clone();
        let preview = s
            .preview_import(&serde_json::to_string(&doc).unwrap(), &room, "wall")
            .unwrap();
        let incoming = preview.project().rooms[0].runs[0].cabinets.last().unwrap();
        assert_eq!(incoming.offset, n(offset));
        assert_eq!(incoming.width, n("30"));
        let id = incoming.id.clone();
        s.validate_change(&preview).unwrap();
        s.apply(preview).unwrap();
        let report = s.report_source();
        let retained = report.project().cabinet("existing").unwrap().2;
        assert_eq!(retained, &existing);
        for part in [
            "existing/finish-right".to_string(),
            format!("{id}/finish-left"),
        ] {
            assert_eq!(report.design().parts.iter().any(|p| p.id == part), covered);
        }
    }
}

#[test]
fn unequal_base_depths_resolve_auto_at_owner_relative_rear_alignment() {
    use FinishFaceMode::*;
    let mut a = cabinet("a", "12", CabinetKind::Base);
    a.depth = n("24");
    a.mount_height = Length::ZERO;
    a.finish_panels = Some(modes(LeaveUncovered, LeaveUncovered));
    a.finish_panels.as_mut().unwrap().base_faces.right = Auto;
    let mut b = cabinet("b", "42", CabinetKind::Base);
    b.depth = n("24");
    b.mount_height = Length::ZERO;
    b.finish_panels = Some(modes(LeaveUncovered, LeaveUncovered));
    let mut p = fixture(vec![a, b]);
    let spans = p.rooms[0].runs[0].platform_spans.as_mut().unwrap();
    for span in spans {
        let is_a = span.members.contains(&"a".to_string());
        span.depth = n(if is_a { "23" } else { "24" });
        span.platform.setback = n(if is_a { "4" } else { "5" });
    }
    // Both bases occupy Y=5..24: 24-23+4 = 24-24+5 = 5.
    let mut s = Session::new(p);
    let prepared = s.project().clone();
    let spans = prepared.rooms[0].runs[0].platform_spans.clone();
    accept(&mut s, prepared);
    let report = s.report_source();
    assert_eq!(report.project().rooms[0].runs[0].platform_spans, spans);
    assert!(
        !report
            .design()
            .parts
            .iter()
            .any(|p| p.role == "kick-finish-panel")
    );
    assert_eq!(
        report
            .project()
            .cabinet("a")
            .unwrap()
            .2
            .finish_panels
            .as_ref()
            .unwrap()
            .base_faces
            .right,
        Auto
    );

    // Explicit Cover remains selected even when hidden, and its collision must
    // be reviewed/rejected without changing the accepted Auto configuration.
    let mut covered = s.project().clone();
    covered
        .cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .base_faces
        .right = Cover;
    let preview = s.preview_project(covered);
    assert!(
        preview
            .design()
            .parts
            .iter()
            .any(|p| p.role == "kick-finish-panel" && p.name == "kick finish right")
    );
    assert!(s.validate_change(&preview).is_err());
    assert!(s.apply(preview).is_err());
    assert_eq!(s.project(), report.project());
}

#[test]
fn insertion_reclaims_facing_auto_neighbor_skins_in_selected_gap() {
    use FinishFaceMode::*;
    let mut p = fixture(vec![
        upper("left", "0", LeaveUncovered, Auto),
        upper("right", "60", Auto, LeaveUncovered),
    ]);
    p.rooms[0].runs[0].length = n("90");
    let mut s = Session::new(p);
    let neighbors = s.project().rooms[0].runs[0].cabinets.clone();
    let gap = layout::gaps(s.project(), "wall", 0, n("54"), n("30"))
        .into_iter()
        .next()
        .unwrap();
    assert_eq!((gap.start, gap.end), (n("30 1/4"), n("59 3/4")));
    let incoming = upper("new", "30", Auto, Auto);
    let fitted = layout::fit_cabinet_to_gap(s.project(), &gap, &incoming).unwrap();
    assert_eq!((fitted.offset, fitted.width), (n("30"), n("30")));
    // Both direct placement and fit/place must use the proposed exposure.
    let direct =
        layout::place_in_gap(s.project(), &gap, &layout::GapItem::cabinet(incoming)).unwrap();
    let preview = s.preview_project(direct);
    s.validate_change(&preview).unwrap();
    let placed =
        layout::place_in_gap(s.project(), &gap, &layout::GapItem::cabinet(fitted)).unwrap();
    accept(&mut s, placed);
    assert_facing_auto_report(&s, &neighbors, "new");
}

fn assert_facing_auto_report(s: &Session, neighbors: &[Cabinet], incoming: &str) {
    let report = s.report_source();
    for neighbor in neighbors {
        assert_eq!(report.project().cabinet(&neighbor.id).unwrap().2, neighbor);
    }
    let c = report.project().cabinet(incoming).unwrap().2;
    assert_eq!((c.offset, c.width), (n("30"), n("30")));
    for id in [
        "left/finish-right".to_owned(),
        "right/finish-left".to_owned(),
        format!("{incoming}/finish-left"),
        format!("{incoming}/finish-right"),
    ] {
        assert!(
            !report.design().parts.iter().any(|part| part.id == id),
            "{id}"
        );
    }
}

#[test]
fn duplicate_reclaims_facing_auto_neighbor_skins_without_resizing_neighbors() {
    use FinishFaceMode::*;
    let mut p = fixture(vec![
        upper("left", "0", LeaveUncovered, Auto),
        upper("right", "60", Auto, LeaveUncovered),
        upper("source", "90", Auto, Auto),
    ]);
    p.rooms[0].runs[0].length = n("120 1/4");
    let mut s = Session::new(p);
    let neighbors = s.project().rooms[0].runs[0].cabinets.clone();
    let gap = layout::gaps(s.project(), "wall", 0, n("54"), n("30"))[0].clone();
    assert_eq!((gap.start, gap.end), (n("30 1/4"), n("59 3/4")));
    let (preview, ids) = s.preview_duplicate_cabinets(&["source".into()]).unwrap();
    let copy = preview.project().cabinet(&ids[0]).unwrap().2;
    assert_eq!((copy.offset, copy.width), (n("30"), n("30")));
    s.validate_change(&preview).unwrap();
    s.apply(preview).unwrap();
    assert_facing_auto_report(&s, &neighbors, &ids[0]);
}

#[test]
fn proposed_gap_keeps_neighbor_explicit_cover_scribe_reserve_and_obstacle_boundaries() {
    use FinishFaceMode::*;
    for (boundary, offset, width) in [
        ("cover", "30 1/2", "29 1/2"),
        ("scribe", "31", "29"),
        ("reserve", "31", "29"),
        ("obstacle", "31 1/4", "28 3/4"),
    ] {
        let mut left = upper("left", "0", LeaveUncovered, Auto);
        if boundary == "cover" {
            left.finish_panels.as_mut().unwrap().faces.right = Cover;
        }
        if boundary == "scribe" {
            left.scribe_right = n("1/2");
        }
        let mut p = fixture(vec![left, upper("right", "60", Auto, LeaveUncovered)]);
        p.rooms[0].runs[0].length = n("90");
        if boundary == "reserve" {
            p.operating_clearances.push(OperatingClearance {
                id: "reserve".into(),
                cabinet_id: "left".into(),
                side: ClearanceSide::Right,
                adjacent_object_id: None,
                reserved_width: n("1/2"),
                required_gap: n("1/2"),
                opening_degrees: None,
                pull_projection: Length::ZERO,
                source: "Synthetic placement regression".into(),
                applicability: "Left cabinet right end".into(),
                site_condition: "Measured half-inch reserve".into(),
                verified_input_basis: None,
            });
        }
        if boundary == "obstacle" {
            p.rooms[0].obstacles.push(Obstacle {
                wall_face: Some(WallFace {
                    run_id: "wall".into(),
                    row: 0,
                }),
                id: "window".into(),
                name: "Window boundary".into(),
                kind: ObstacleKind::Window,
                x: n("30"),
                y: Length::ZERO,
                z: n("54"),
                width: n("1"),
                depth: n("1"),
                height: n("30"),
                clearance: Length::ZERO,
            });
        }
        let mut s = Session::new(p);
        let neighbors = s.project().rooms[0].runs[0].cabinets.clone();
        let gap = layout::gaps(s.project(), "wall", 0, n("54"), n("30"))[0].clone();
        let incoming = upper("new", "30", Auto, Auto);
        assert!(
            layout::place_in_gap(
                s.project(),
                &gap,
                &layout::GapItem::cabinet(incoming.clone())
            )
            .is_err(),
            "{boundary}"
        );
        let fitted = layout::fit_cabinet_to_gap(s.project(), &gap, &incoming).unwrap();
        assert_eq!(
            (fitted.offset, fitted.width),
            (n(offset), n(width)),
            "{boundary}"
        );
        let placed =
            layout::place_in_gap(s.project(), &gap, &layout::GapItem::cabinet(fitted)).unwrap();
        accept(&mut s, placed);
        let report = s.report_source();
        for c in &neighbors {
            assert_eq!(report.project().cabinet(&c.id).unwrap().2, c);
        }
        assert!(
            report
                .design()
                .parts
                .iter()
                .any(|p| p.id == "new/finish-left")
        );
        for id in ["new/finish-right", "right/finish-left"] {
            assert!(!report.design().parts.iter().any(|p| p.id == id));
        }
    }
}
