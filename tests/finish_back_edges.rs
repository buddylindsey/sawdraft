//! #83: cabinet back finishes cap selected side skins at the actual rear.
//! Expected extents are drawn from the case faces and actual finish thickness.
use sawdraft::{
    application::{PurchaseBasis, Session},
    defaults,
    measure::Length,
    model::*,
    placement,
};

fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn fixture(actual: &str) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    let mut run = Run::new("Back finish wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    let mut c = Cabinet::preset(CabinetKind::Upper, "Back fixture");
    c.id = "a".into();
    c.offset = n("30");
    c.width = n("30");
    c.height = n("30");
    c.depth = n("24 3/4");
    c.mount_height = n("54");
    c.mounting_fasteners = Some(4);
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    for (id, thickness) in [("finish", actual), ("finish-measured", "3/16")] {
        let mut material = p.material("ply14").unwrap().clone();
        material.id = id.into();
        material.name = format!("Finish plywood {id}");
        material.nominal = "1/4".into();
        material.thickness = n(thickness);
        material.rough_thickness = n(thickness);
        material.grain = Grain::Any;
        material.purchase_allowance_percent = 0.;
        p.materials.push(material);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply14")
            .unwrap()
            .clone();
        stock.id = format!("offer-{id}");
        stock.material_id = id.into();
        stock.width = n("48");
        stock.length = n("96");
        stock.price_cents = Some(5000);
        stock.available = None;
        stock.existing = false;
        stock.price_unit = PriceUnit::Each;
        stock.package_quantity = 1;
        p.stocks.push(stock);
    }
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId(
            if actual == "1/4" {
                "finish"
            } else {
                "finish-measured"
            }
            .into(),
        ),
        trim_allowance: n("1/8"),
    });
    select(&mut p, false, false, false);
    p
}

fn select(p: &mut Project, left: bool, right: bool, back: bool) {
    let mode = |yes| {
        if yes {
            FinishFaceMode::Cover
        } else {
            FinishFaceMode::LeaveUncovered
        }
    };
    p.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: mode(left),
            right: mode(right),
            back: mode(back),
        },
        ..Default::default()
    });
}

fn accept(s: &mut Session, next: Project) {
    let before = s.project().clone();
    let preview = s.preview_project(next);
    assert_eq!(
        s.project(),
        &before,
        "preview must not mutate the accepted project"
    );
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}

#[test]
fn rear_obstacles_use_actual_thickness_in_both_island_rows() {
    // Row 0 rear cap: [24 3/4, 24 15/16]. Row 1 with no row-0
    // cabinet and gap 2: [2, 2 3/16]. Touching is allowed; overlap is not.
    for (row, y, blocked) in [
        (0, "24 3/4", true),
        (0, "24 7/8", true),
        (0, "24 15/16", false),
        (1, "1 7/8", false),
        (1, "2", true),
        (1, "2 1/8", true),
    ] {
        let mut p = fixture("3/16");
        let run = &mut p.rooms[0].runs[0];
        run.kind = RunKind::Island;
        run.row_gap = n("2");
        run.x = Length::ZERO;
        run.y = Length::ZERO;
        run.cabinets[0].row = row;
        let x = if row == 0 { "31" } else { "121" };
        p.rooms[0].obstacles.push(Obstacle {
            id: "rear-obstacle".into(),
            name: "Rear obstruction".into(),
            kind: ObstacleKind::Plumbing,
            wall_face: Some(WallFace {
                run_id: "wall".into(),
                row,
            }),
            x: n(x),
            y: n(y),
            z: n("60"),
            width: n("1"),
            depth: n("1/8"),
            height: n("1"),
            clearance: Length::ZERO,
        });
        // Introduce the row-1 obstacle in the candidate: before adding the
        // cap the body itself occupied that interval. Existing-error acceptance
        // must not be confused with rejection of a new impossible placement.
        let candidate_obstacles = if row == 1 {
            std::mem::take(&mut p.rooms[0].obstacles)
        } else {
            vec![]
        };
        let mut session = Session::new(p);
        let before = session.project().clone();
        let mut next = before.clone();
        next.rooms[0].obstacles.extend(candidate_obstacles);
        select(&mut next, false, false, true);
        let preview = session.preview_project(next);
        assert_eq!(
            preview
                .design()
                .issues
                .iter()
                .any(|i| i.severity == Severity::Error && i.message.contains("obstruct")),
            blocked,
            "row {row}, Y={y}: {:?}",
            preview.design().issues
        );
        if blocked {
            assert!(session.apply(preview).is_err());
            assert_eq!(session.project(), &before);
        } else {
            session.apply(preview).unwrap();
        }
    }
}

#[test]
fn opposing_island_rows_count_each_rear_cap_once() {
    let mut p = fixture("3/16");
    let run = &mut p.rooms[0].runs[0];
    run.kind = RunKind::Island;
    run.row_gap = n("2");
    run.cabinets[0].kind = CabinetKind::Base;
    run.cabinets[0].mount_height = Length::ZERO;
    let mut opposite = run.cabinets[0].clone();
    opposite.id = "b".into();
    opposite.sections = Cabinet::preset(CabinetKind::Base, "Opposite").sections;
    opposite.row = 1;
    opposite.offset = n("120");
    run.cabinets.push(opposite);
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    select(&mut next, true, true, true);
    next.cabinet_mut("b").unwrap().finish_panels =
        next.cabinet("a").unwrap().2.finish_panels.clone();
    accept(&mut session, next);
    let r = session.report_source();
    let (_, run, a) = r.project().cabinet("a").unwrap();
    let b = r.project().cabinet("b").unwrap().2;
    let front = placement::envelope(r.project(), run, a);
    let rear = placement::envelope(r.project(), run, b);
    assert_eq!(
        placement::island_rear_plane(r.project(), run),
        n("24 15/16")
    );
    assert_eq!(placement::body_origin(r.project(), run, b)[1], n("27 1/8"));
    assert_eq!(rear.y - (front.y + front.depth), n("2"));
    assert_eq!(rear.x, n("29 13/16"));
    assert_eq!(rear.width, n("30 3/8"));
}

#[test]
fn legacy_back_conflict_is_scoped_to_the_same_face() {
    for surface in [Surface::PlainPanel, Surface::DecorativePanel] {
        let mut p = fixture("1/4");
        p.cabinet_mut("a").unwrap().surfaces.back = surface;
        let mut session = Session::new(p);
        let before = session.project().clone();
        let mut next = before.clone();
        select(&mut next, false, false, true);
        let preview = session.preview_project(next);
        assert!(
            preview
                .blocking_errors()
                .iter()
                .any(|e| e.contains("back") && e.contains("replace"))
        );
        assert!(session.apply(preview).is_err());
        assert_eq!(session.project(), &before);
    }
    let mut p = fixture("1/4");
    p.cabinet_mut("a").unwrap().surfaces.left = Surface::PlainPanel;
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    select(&mut next, false, false, true);
    accept(&mut session, next);
    assert!(
        session
            .report_source()
            .design()
            .parts
            .iter()
            .any(|p| p.id == "a/finish-back")
    );
}

#[test]
fn reopening_legacy_back_with_cover_intent_preserves_panel_and_reports_conflict() {
    for surface in [Surface::PlainPanel, Surface::DecorativePanel] {
        let mut p = fixture("1/4");
        p.cabinet_mut("a").unwrap().surfaces.back = surface;
        let legacy = Session::new(p.clone()).report_source();
        // A blocking cabinet conflict preserves physical parts but makes them
        // unready under the existing engine error contract.
        let mut expected_parts = legacy.design().parts.clone();
        for part in &mut expected_parts {
            if part.cabinet_id == "a" {
                part.ready = false;
            }
        }
        let legacy_parts: Vec<_> = expected_parts
            .iter()
            .filter(|part| part.id.starts_with("a/end-back"))
            .cloned()
            .collect();
        assert!(!legacy_parts.is_empty());
        // Earlier versions accepted and persisted Cover while back intent was
        // inert. Load that combination directly, without candidate preparation.
        select(&mut p, false, false, true);
        let path =
            std::env::temp_dir().join(format!("legacy-back-cover-{}.json", uuid::Uuid::new_v4()));
        let mut session = Session::new(p);
        session.save_as(&path).unwrap();
        drop(session);
        let reopened = Session::open_owned(&path).unwrap();
        let report = reopened.report_source();
        assert!(
            report
                .design()
                .parts
                .iter()
                .all(|p| p.id != "a/finish-back")
        );
        assert_eq!(
            report
                .design()
                .parts
                .iter()
                .filter(|part| part.id.starts_with("a/end-back"))
                .cloned()
                .collect::<Vec<_>>(),
            legacy_parts
        );
        assert!(report.design().issues.iter().any(|issue| {
            issue.severity == Severity::Error
                && issue.message.contains("existing back applied panel")
                && issue.message.contains("Replace")
        }));
        assert_eq!(report.design().parts, expected_parts);
        assert!(
            report
                .calculations()
                .unwrap()
                .cuts
                .sheets
                .iter()
                .flat_map(|sheet| &sheet.placements)
                .all(|cut| cut.part_id != "a/finish-back")
        );
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn back_demand_and_alias_survive_scope_and_missing_finish_variant() {
    let mut session = Session::new(fixture("1/4"));
    let mut next = session.project().clone();
    select(&mut next, true, true, true);
    accept(&mut session, next);
    let held = session.report_source();
    let scoped = held
        .with_scope(
            "cabinet",
            "a",
            "Back fixture",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    assert!(
        scoped
            .aliases()
            .part("a/finish-back", 1)
            .unwrap()
            .contains("FIN-B")
    );
    let calc = scoped.calculations().unwrap();
    assert_eq!(
        calc.cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .filter(|p| p.part_id == "a/finish-back")
            .count(),
        1
    );
    let mut next = session.project().clone();
    next.plywood_families.push(PlywoodFamily {
        id: "missing-finish".into(),
        name: "Missing finish".into(),
        variants: vec![],
        appearance: None,
    });
    next.finish_panels.as_mut().unwrap().material =
        PlywoodChoice::FamilyId("missing-finish".into());
    accept(&mut session, next);
    let unresolved = session.report_source();
    let part = unresolved
        .design()
        .parts
        .iter()
        .find(|p| p.id == "a/finish-back")
        .unwrap();
    assert!(!part.ready);
    assert!(!unresolved.calculations_ready());
    assert!(
        unresolved.design().unresolved_plywood[&part.id]
            .iter()
            .any(|r| r.family_id == "missing-finish")
    );
    assert_eq!(
        held.design()
            .parts
            .iter()
            .find(|p| p.id == "a/finish-back")
            .unwrap()
            .thickness,
        n("1/4")
    );
}

#[test]
fn right_only_skin_extends_the_back_at_the_right_case_face() {
    let mut session = Session::new(fixture("1/4"));
    let mut next = session.project().clone();
    select(&mut next, false, true, true);
    accept(&mut session, next);
    let source = session.report_source();
    let back = source
        .design()
        .parts
        .iter()
        .find(|part| part.id == "a/finish-back")
        .unwrap();
    // Zero insets: the left case face stays X=0; only the right adds 1/4 inch.
    assert_eq!(back.origin[0], Length::ZERO);
    assert_eq!(back.finished_width, n("30 1/4"));
    assert_eq!(back.origin[1], n("-1/4"));
    assert_eq!(back.width, n("30 1/2"));
    assert!(
        !source
            .design()
            .parts
            .iter()
            .any(|p| p.id == "a/finish-left")
    );
    assert!(
        source
            .design()
            .parts
            .iter()
            .any(|p| p.id == "a/finish-right")
    );
}
