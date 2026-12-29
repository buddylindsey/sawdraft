//! #87: deliberate, atomic replacement through Session, then captured reports.
//! New API: Session::preview_cabinet_finish_replacement(id, &[FinishCoverageFace])
//! -> Result<ChangePreview, String>. It replaces only the named physical faces,
//! selecting Cover in the same prepared candidate; preview remains read-only.
use sawdraft::{
    application::{FinishCoverageFace as Face, ReportSource, Session},
    defaults,
    measure::Length,
    model::*,
};

fn n(value: &str) -> Length {
    value.parse().unwrap()
}

fn fixture(surface: Surface) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("300");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    let mut run = Run::new("Replacement wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("240");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    for (id, offset) in [("a", "30"), ("b", "90")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        c.surfaces.left = surface;
        c.surfaces.right = surface;
        c.surfaces.back = surface;
        c.surfaces.panel_material = Some("legacy-sheet".into());
        c.finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::LeaveUncovered,
                right: FinishFaceMode::LeaveUncovered,
                back: FinishFaceMode::LeaveUncovered,
            },
            ..Default::default()
        });
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    // Distinct owned old stock and new stock: replacement must not retag either.
    for (id, actual, owned) in [("legacy-sheet", "3/8", true), ("new-finish", "1/4", false)] {
        let mut m = p.material("ply14").unwrap().clone();
        m.id = id.into();
        m.name = id.into();
        m.nominal = if owned { "3/8" } else { "1/4" }.into();
        m.thickness = n(actual);
        m.rough_thickness = n(actual);
        m.purchase_allowance_percent = 0.;
        p.materials.push(m);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply14")
            .unwrap()
            .clone();
        stock.id = format!("stock-{id}");
        stock.material_id = id.into();
        stock.width = n("48");
        stock.length = n("96");
        stock.existing = owned;
        stock.available = if owned { Some(8) } else { None };
        stock.price_cents = Some(5000);
        p.stocks.push(stock);
    }
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("new-finish".into()),
        trim_allowance: n("1/8"),
    });
    p
}

fn key(face: Face) -> &'static str {
    match face {
        Face::Left => "left",
        Face::Right => "right",
        Face::Back => "back",
        Face::Front => panic!("cabinet has no front finish target"),
    }
}

fn legacy_parts(source: &ReportSource, owner: &str, face: Face) -> Vec<Part> {
    let prefix = format!("{owner}/end-{}", key(face));
    source
        .design()
        .parts
        .iter()
        .filter(|p| p.id == prefix || p.id.starts_with(&format!("{prefix}/")))
        .cloned()
        .collect()
}

fn assert_stock_unchanged(before: &Project, after: &Project) {
    assert_eq!(after.materials, before.materials);
    assert_eq!(after.stocks, before.stocks);
    assert_eq!(after.profiles, before.profiles);
    assert_eq!(
        after.cabinet("a").unwrap().2.surfaces.panel_material,
        Some("legacy-sheet".into())
    );
    assert_eq!(
        after.cabinet("b").unwrap().2,
        before.cabinet("b").unwrap().2
    );
}

fn assert_cover(source: &ReportSource, face: Face, fitted_width: &str) {
    let id = format!("a/finish-{}", key(face));
    let parts: Vec<_> = source
        .design()
        .parts
        .iter()
        .filter(|p| p.id == id)
        .collect();
    assert_eq!(parts.len(), 1, "exactly one new physical covering per face");
    let part = parts[0];
    assert_eq!(part.cabinet_id, "a");
    assert_eq!(part.run_id, "wall");
    assert_eq!(part.material_id, "new-finish");
    assert_eq!(part.quantity, 1);
    assert_eq!(part.thickness, n("1/4"));
    assert_eq!(part.finished_width, n(fitted_width));
    assert_eq!(part.finished_length, n("30"));
    assert_eq!(part.width, n(fitted_width) + n("1/4"));
    assert_eq!(part.length, n("30 1/4"));
    assert_eq!(part.grain, Grain::AlongLength);
    assert!(!part.allow_rotation);
    assert!(part.ready);
    assert!(
        legacy_parts(source, "a", face).is_empty(),
        "substrate AND decorative trim must be superseded"
    );
    let calc = source.calculations().unwrap();
    assert_eq!(
        calc.cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .filter(|p| p.part_id == id)
            .count(),
        1,
        "one raw blank in cutting demand"
    );
    let prefix = format!("a/end-{}", key(face));
    assert!(
        calc.cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .all(|p| !p.part_id.starts_with(&prefix))
    );
}

#[test]
fn plain_and_decorative_each_side_and_back_replace_only_after_acceptance() {
    for treatment in [Surface::PlainPanel, Surface::DecorativePanel] {
        for face in [Face::Left, Face::Right, Face::Back] {
            let mut s = Session::new(fixture(treatment));
            let held = s.report_source();
            let before = s.project().clone();
            let old = legacy_parts(&held, "a", face);
            assert_eq!(
                old.len(),
                if treatment == Surface::DecorativePanel {
                    3
                } else {
                    1
                }
            );
            assert_eq!(old[0].material_id, "legacy-sheet");
            assert_eq!(old[0].thickness, n("3/8"));
            assert_eq!(
                old[0].finished_width,
                n(if face == Face::Back { "30" } else { "24 3/4" })
            );
            assert_eq!(old[0].finished_length, n("30"));
            let preview = s.preview_cabinet_finish_replacement("a", &[face]).unwrap();
            assert_eq!(s.project(), &before);
            assert_eq!(s.design().parts, held.design().parts);
            let explanation = preview.summary().join(" ").to_lowercase();
            assert!(
                explanation.contains(key(face)),
                "review must identify the replaced face: {explanation}"
            );
            assert!(
                explanation.contains(if treatment == Surface::DecorativePanel {
                    "decorative"
                } else {
                    "plain"
                }),
                "review must identify the existing treatment before discarding it: {explanation}"
            );
            assert!(
                preview.blocking_errors().is_empty(),
                "{:?}",
                preview.blocking_errors()
            );
            assert!(
                !preview
                    .design()
                    .parts
                    .iter()
                    .any(|p| p.id.starts_with(&format!("a/end-{}", key(face))))
            );
            assert_eq!(
                preview
                    .design()
                    .parts
                    .iter()
                    .filter(|p| p.id == format!("a/finish-{}", key(face)))
                    .count(),
                1
            );
            drop(preview); // Cancel is dropping the review, not another mutation.
            assert_eq!(s.project(), &before);
            assert!(!s.can_undo());
            let preview = s.preview_cabinet_finish_replacement("a", &[face]).unwrap();
            let prepared_parts = preview.design().parts.clone();
            s.apply(preview).unwrap();
            let accepted = s.report_source();
            assert_eq!(
                accepted.design().parts,
                prepared_parts,
                "apply must use the reviewed geometry"
            );
            assert_cover(
                &accepted,
                face,
                if face == Face::Back { "30" } else { "24" },
            );
            assert_eq!(accepted.design().openings, held.design().openings);
            assert_stock_unchanged(&before, s.project());
            for other in [Face::Left, Face::Right, Face::Back]
                .into_iter()
                .filter(|f| *f != face)
            {
                assert_eq!(
                    legacy_parts(&accepted, "a", other),
                    legacy_parts(&held, "a", other)
                );
            }
            assert_eq!(
                legacy_parts(&held, "a", face),
                old,
                "captured reports retain the accepted old design"
            );
            assert!(!held.design().parts.iter().any(|p| p.role == "finish-panel"));
        }
    }
}

#[test]
fn multiple_replacements_coordinate_one_face_each_without_erasing_unselected_stock() {
    let mut s = Session::new(fixture(Surface::DecorativePanel));
    let before = s.project().clone();
    let held = s.report_source();
    let preview = s
        .preview_cabinet_finish_replacement("a", &[Face::Left, Face::Back])
        .unwrap();
    assert_eq!(s.project(), &before);
    assert_eq!(
        preview.project().cabinet("a").unwrap().2.surfaces.right,
        Surface::DecorativePanel
    );
    assert_stock_unchanged(&before, preview.project());
    s.apply(preview).unwrap();
    let r = s.report_source();
    assert_cover(&r, Face::Left, "24");
    // Rear cap spans the 30-inch case plus the selected 1/4-inch LEFT skin.
    // The untouched legacy right panel must not become another finish extension.
    assert_cover(&r, Face::Back, "30 1/4");
    assert_eq!(
        r.design()
            .parts
            .iter()
            .filter(|p| p.role == "finish-panel")
            .count(),
        2
    );
    assert_eq!(
        legacy_parts(&r, "a", Face::Right),
        legacy_parts(&held, "a", Face::Right)
    );
    let calc = r.calculations().unwrap();
    assert_eq!(
        calc.cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .filter(|p| p.part_id == "a/end-right")
            .count(),
        1
    );
    assert_stock_unchanged(&before, r.project());
}

#[test]
fn dormant_legacy_load_and_no_sheet_surfaces_stay_inert_until_explicit_cover() {
    for surface in [Surface::Unfinished, Surface::FinishedCarcass] {
        let mut p = fixture(surface);
        p.finish_panels = None;
        for c in &mut p.rooms[0].runs[0].cabinets {
            c.finish_panels = None;
        }
        let mut s = Session::new(p);
        let path =
            std::env::temp_dir().join(format!("replacement-inert-{}.json", uuid::Uuid::new_v4()));
        let before = s.project().clone();
        let parts = s.design().parts.clone();
        assert!(!parts.iter().any(|p| p.role == "applied-panel"
            || p.role == "finish-panel"
            || p.role == "decorative-trim"));
        s.save_as(&path).unwrap();
        drop(s);
        let mut s = Session::open_owned(&path).unwrap();
        assert_eq!(s.project(), &before);
        assert_eq!(s.design().parts, parts);
        let _ = s.report_source().finish_coverage_suggestions();
        assert_eq!(s.project(), &before);
        // Enable the feature with every face explicitly left uncovered first.
        let mut next = s.project().clone();
        next.finish_panels = fixture(surface).finish_panels;
        for c in &mut next.rooms[0].runs[0].cabinets {
            c.finish_panels = fixture(surface)
                .cabinet("a")
                .unwrap()
                .2
                .finish_panels
                .clone();
        }
        s.apply(s.preview_project(next)).unwrap();
        assert_eq!(
            s.design().parts,
            parts,
            "enabling with no chosen faces adds no sheet"
        );
        let enabled = s.project().clone();
        let preview = s
            .preview_cabinet_finish_replacement("a", &[Face::Right])
            .unwrap();
        assert_eq!(s.project(), &enabled);
        drop(preview);
        assert_eq!(s.project(), &enabled);
        s.apply(
            s.preview_cabinet_finish_replacement("a", &[Face::Right])
                .unwrap(),
        )
        .unwrap();
        let r = s.report_source();
        assert_cover(&r, Face::Right, "24");
        assert_eq!(
            r.design()
                .parts
                .iter()
                .filter(|p| p.role == "finish-panel")
                .count(),
            1
        );
        let c = r.project().cabinet("a").unwrap().2;
        assert_eq!(c.surfaces.left, surface);
        assert_eq!(c.surfaces.back, surface);
        assert_stock_unchanged(&enabled, s.project());
        drop(s);
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn cut_panel_trim_and_stile_replacement_preserves_review_history_undo_and_reopen() {
    let mut s = Session::new(fixture(Surface::DecorativePanel));
    let source = s.report_source();
    let calc = source.calculations().unwrap();
    let buying = sawdraft::project_work::procurement(
        source.project(),
        source.design(),
        &calc.cuts,
        &calc.estimate,
        &source.project().id,
    );
    let basis = buying.rows.iter().find(|row| matches!(&row.basis, SupplyBasis::Sheet { material_id, .. } if material_id == "legacy-sheet")).unwrap().basis.clone();
    s.record_material(MaterialRecord {
        id: "legacy-sheet-receipt".into(),
        scope_id: s.project().id.clone(),
        basis,
        available_quantity: 1.,
        ordered_quantity: 1.,
        received_quantity: 1.,
        source: "Old panel stock receipt".into(),
        recorded_revision: 0,
    })
    .unwrap();
    let ids = ["a/end-left", "a/end-left/trim-top", "a/frame-left"];
    let old: Vec<_> = ids
        .iter()
        .map(|id| {
            s.design()
                .parts
                .iter()
                .find(|p| p.id == *id)
                .unwrap()
                .clone()
        })
        .collect();
    for id in ids {
        s.record_part_quantities(id, 1, 0).unwrap();
    }
    let before = s.project().clone();
    let held = s.report_source();
    let review = s
        .preview_cabinet_finish_replacement("a", &[Face::Left])
        .unwrap();
    for part in &old {
        let impact = review
            .impacts()
            .iter()
            .find(|i| i.part_id == part.id)
            .expect("review exposes all superseded cut work");
        assert_eq!(impact.before, *part);
        assert_eq!(impact.state, BuildState::Cut);
        if part.id.starts_with("a/end-left") {
            assert!(impact.after.is_none());
        } else {
            assert_ne!(impact.after.as_ref().unwrap().width, part.width);
        }
    }
    assert_eq!(s.project(), &before);
    drop(review);
    assert_eq!(s.design().parts, held.design().parts);
    // Ordinary Cover cannot silently convert a decorative treatment.
    let mut illegal = before.clone();
    illegal
        .cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .faces
        .left = FinishFaceMode::Cover;
    assert!(s.apply(s.preview_project(illegal)).is_err());
    assert_eq!(s.project(), &before);
    // A reviewed replacement is also subject to ordinary stale-review rejection.
    let stale = s
        .preview_cabinet_finish_replacement("a", &[Face::Left])
        .unwrap();
    let mut renamed = before.clone();
    renamed.name = "New accepted project title".into();
    s.apply(s.preview_project(renamed)).unwrap();
    let renamed = s.project().clone();
    assert!(s.apply(stale).is_err());
    assert_eq!(s.project(), &renamed);
    s.apply(
        s.preview_cabinet_finish_replacement("a", &[Face::Left])
            .unwrap(),
    )
    .unwrap();
    assert_eq!(s.project().progress, before.progress);
    assert_eq!(s.project().material_records, before.material_records);
    assert_stock_unchanged(&before, s.project());
    for part in &old {
        let record = s.project().progress.get(&part.id).unwrap();
        assert_eq!(record.original.as_ref(), Some(part));
        assert_eq!(record.cut_quantity, Some(1));
        let change = s
            .project()
            .build_history
            .iter()
            .find(|h| h.part_id == part.id)
            .expect("accepted change retains superseded physical work");
        assert_eq!(change.before, *part);
        assert_eq!(change.cut_quantity, Some(1));
        assert_eq!(change.assembled_quantity, Some(0));
        if part.id.starts_with("a/end-left") {
            assert!(change.after.is_none());
        }
    }
    assert!(
        !s.project().progress.contains_key("a/finish-left"),
        "a new skin is not already cut"
    );
    let accepted_parts = s.design().parts.clone();
    let history = s.project().build_history.clone();
    assert_cover(&s.report_source(), Face::Left, "24");
    assert!(s.undo());
    assert_eq!(
        s.design().parts,
        held.design().parts,
        "undo restores exact original geometry and identities"
    );
    assert_eq!(
        s.project().cabinet("a").unwrap().2,
        before.cabinet("a").unwrap().2
    );
    assert_eq!(s.project().progress, before.progress);
    assert_eq!(
        s.project().build_history,
        history,
        "undo cannot erase already superseded work"
    );
    assert_stock_unchanged(&before, s.project());
    assert!(s.redo());
    assert_eq!(s.design().parts, accepted_parts);
    assert_eq!(s.project().build_history, history);
    let path =
        std::env::temp_dir().join(format!("replacement-history-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    let accepted = s.project().clone();
    drop(s);
    let reopened = Session::open_owned(&path).unwrap();
    assert_eq!(reopened.project(), &accepted);
    assert_eq!(reopened.design().parts, accepted_parts);
    assert_cover(&reopened.report_source(), Face::Left, "24");
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
