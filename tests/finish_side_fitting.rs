//! #80: explicit cabinet side finishes through the GUI's accepted-candidate seam.
//! All dimensions below are worked from the nominal frame/case datums, not snapshots.
use sawdraft::{
    application::{ReportSource, Session},
    defaults,
    measure::Length,
    model::*,
    placement,
};

fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    let mut r = Run::new("Finish wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("180");
    r.fitting_allowance = Length::ZERO;
    r.platform.enabled = false;
    let mut c = Cabinet::preset(CabinetKind::Upper, "Side fixture");
    c.id = "a".into();
    c.offset = n("12");
    c.width = n("30");
    c.height = n("30");
    // Actual 3/4 frame means the frame-back plane is Y=24, not 24 3/4.
    c.depth = n("24 3/4");
    c.mount_height = n("54");
    c.mounting_fasteners = Some(4);
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    r.cabinets = vec![c];
    p.rooms[0].runs = vec![r];
    for (id, actual) in [("finish-quarter", "1/4"), ("finish-measured", "3/16")] {
        let mut m = p.material("ply14").unwrap().clone();
        m.id = id.into();
        m.name = format!("Walnut finish {id}");
        m.nominal = "1/4".into();
        m.thickness = n(actual);
        m.rough_thickness = n(actual);
        // The physical part must enforce vertical grain even if stock permits any.
        m.grain = Grain::Any;
        m.purchase_allowance_percent = 0.;
        p.materials.push(m);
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
        material: PlywoodChoice::MaterialId("finish-quarter".into()),
        trim_allowance: n("1/8"),
    });
    p
}

fn select(p: &mut Project, id: &str, left: bool, right: bool) {
    p.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: if left {
                FinishFaceMode::Cover
            } else {
                FinishFaceMode::LeaveUncovered
            },
            right: if right {
                FinishFaceMode::Cover
            } else {
                FinishFaceMode::LeaveUncovered
            },
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::LeaveUncovered,
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    });
}

fn accept(s: &mut Session, next: Project) {
    let before = s.project().clone();
    let preview = s.preview_project(next);
    assert_eq!(s.project(), &before, "preview must be read only");
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}

fn skins<'a>(r: &'a ReportSource, id: &str) -> Vec<&'a Part> {
    let mut v: Vec<_> = r
        .design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == id && p.material_id.starts_with("finish-"))
        .collect();
    v.sort_by_key(|p| p.origin[0]);
    v
}
fn part<'a>(r: &'a ReportSource, id: &str) -> &'a Part {
    r.design().parts.iter().find(|p| p.id == id).unwrap()
}
fn bounds(r: &ReportSource, id: &str) -> Zone {
    let (_, run, c) = r.project().cabinet(id).unwrap();
    placement::envelope(r.project(), run, c)
}
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-8,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn fitted_sides_use_case_faces_and_only_extend_outer_stile_edges() {
    // IL, IR, actual stock, L/R selection, expected outward extensions.
    for (il, ir, mat, t, left, right, el, er) in [
        ("0", "0", "finish-quarter", "1/4", true, true, "1/4", "1/4"),
        ("1/4", "1/4", "finish-quarter", "1/4", true, true, "0", "0"),
        (
            "1/8",
            "3/8",
            "finish-measured",
            "3/16",
            true,
            true,
            "1/16",
            "0",
        ),
        (
            "0",
            "0",
            "finish-measured",
            "3/16",
            false,
            true,
            "0",
            "3/16",
        ),
        ("1/8", "0", "finish-quarter", "1/4", true, false, "1/8", "0"),
        ("0", "0", "finish-quarter", "1/4", false, false, "0", "0"),
    ] {
        let mut p = fixture();
        p.profiles[0].case_inset_left = n(il);
        p.profiles[0].case_inset_right = n(ir);
        p.finish_panels.as_mut().unwrap().material = PlywoodChoice::MaterialId(mat.into());
        select(&mut p, "a", false, false);
        let mut s = Session::new(p);
        let before = s.report_source();
        let mut next = s.project().clone();
        select(&mut next, "a", left, right);
        let preview = s.preview_project(next);
        assert_eq!(preview.project().cabinet("a").unwrap().2.width, n("30"));
        assert_eq!(preview.design().openings, before.design().openings);
        s.apply(preview).unwrap();
        let r = s.report_source();
        let panels = skins(&r, "a");
        assert_eq!(
            panels.len(),
            usize::from(left) + usize::from(right),
            "selected sides must emit real finish parts"
        );
        assert_eq!(bounds(&r, "a").width, n("30") + n(el) + n(er));
        assert_eq!(bounds(&r, "a").x, n("12") - n(el));
        for (side, extension, x) in [("left", n(el), -n(el)), ("right", n(er), n("28 1/2"))] {
            let id = format!("a/frame-{side}");
            let stile = part(&r, &id);
            assert_eq!(stile.finished_width, n("1 1/2") + extension);
            assert_eq!(stile.width, part(&before, &id).width + extension);
            assert_eq!(stile.origin[0], x);
            assert_eq!(stile.material_id, part(&before, &id).material_id);
        }
        let mut expected_x = vec![];
        if left {
            expected_x.push(n(il) - n(t));
        }
        if right {
            expected_x.push(n("30") - n(ir));
        }
        for (panel, x) in panels.iter().zip(expected_x) {
            assert_eq!(panel.origin, [x, Length::ZERO, Length::ZERO]);
            assert_eq!(panel.axes, [Axis::Y, Axis::Z]);
            assert_eq!(panel.thickness, n(t));
            assert_eq!(
                (panel.finished_width, panel.finished_length),
                (n("24"), n("30"))
            );
            assert_eq!((panel.width, panel.length), (n("24 1/4"), n("30 1/4")));
        }
        assert_eq!(r.design().openings, before.design().openings);
        assert_eq!(r.design().hardware, before.design().hardware);
        for old in &before.design().parts {
            if old.id != "a/frame-left" && old.id != "a/frame-right" {
                assert_eq!(
                    part(&r, &old.id),
                    old,
                    "finish changed interior/front/rail part {}",
                    old.id
                );
            }
        }
        assert_eq!(r.project().profiles, before.project().profiles);
    }
}

#[test]
fn raw_blanks_grain_aliases_and_wider_hardwood_reach_captured_cut_and_buy_outputs_once() {
    let mut p = fixture();
    // A nonzero inherited allowance catches adding both profile and finish trim.
    p.profiles[0].edge_allowance = n("1/8");
    p.cutting.kerf = Length::ZERO;
    p.cutting.trim = Length::ZERO;
    p.cutting.use_offcuts = false;
    select(&mut p, "a", false, false);
    let mut b = p.cabinet("a").unwrap().2.clone();
    b.id = "b".into();
    b.sections[0].id = new_id("section");
    b.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    b.offset = n("60");
    // Floor box's 34-inch total includes a 4-inch independent base: skin is 30 high.
    b.kind = CabinetKind::Base;
    b.height = n("34");
    p.rooms[0].runs[0].platform.enabled = true;
    p.rooms[0].runs[0].platform.height = n("4");
    p.rooms[0].runs[0].cabinets.push(b);
    let mut s = Session::new(p);
    let before = s.report_source();
    let mut next = s.project().clone();
    for id in ["a", "b"] {
        select(&mut next, id, true, true);
    }
    accept(&mut s, next);
    let r = s.report_source();
    let panels: Vec<_> = [skins(&r, "a"), skins(&r, "b")].concat();
    assert_eq!(
        panels.len(),
        4,
        "four selected sides must enter captured cutting and buying demand"
    );
    let mut aliases = std::collections::BTreeSet::new();
    for p in &panels {
        assert!(p.ready);
        assert_eq!(p.quantity, 1);
        assert_eq!((p.finished_width, p.finished_length), (n("24"), n("30")));
        assert_eq!((p.width, p.length), (n("24 1/4"), n("30 1/4")));
        assert_eq!(p.origin[1..], [Length::ZERO, Length::ZERO]);
        assert_eq!(p.axes, [Axis::Y, Axis::Z]);
        assert_eq!(p.grain, Grain::AlongLength);
        assert!(!p.allow_rotation);
        let alias = r.aliases().part(&p.id, 1).unwrap();
        assert!(alias.starts_with(r.aliases().cabinet(&p.cabinet_id).unwrap()));
        assert!(
            !alias
                .rsplit('-')
                .next()
                .unwrap()
                .strip_prefix('P')
                .is_some_and(|v| v.chars().all(|c| c.is_ascii_digit())),
            "finish alias must identify its face rather than a list position: {alias}"
        );
        assert!(aliases.insert(alias.to_string()));
    }
    let calc = r.calculations().unwrap();
    let sheets: Vec<_> = calc
        .cuts
        .sheets
        .iter()
        .filter(|s| s.material_id == "finish-quarter")
        .collect();
    // 2*24.25 > 48; 3*30.25 <= 96; 4*30.25 > 96: exactly two sheets.
    assert_eq!(sheets.len(), 2);
    let placements: Vec<_> = sheets.iter().flat_map(|s| &s.placements).collect();
    assert_eq!(placements.len(), 4);
    for p in &panels {
        let cuts: Vec<_> = placements
            .iter()
            .filter(|cut| cut.part_id == p.id)
            .collect();
        assert_eq!(cuts.len(), 1);
        assert!(!cuts[0].rotated);
        assert_eq!((cuts[0].width, cuts[0].length), (n("24 1/4"), n("30 1/4")));
        assert!(!calc.cuts.exclusions.iter().any(|e| e.part_id == p.id));
    }
    let lines: Vec<_> = calc
        .estimate
        .lines
        .iter()
        .filter(|l| l.id == "offer-finish-quarter")
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "compatible finish stock must be bought once across owners"
    );
    assert_eq!(lines[0].purchase_quantity, 2);
    assert_eq!(lines[0].purchase_cost_cents, Some(10000));
    let consumption = calc
        .estimate
        .materials
        .iter()
        .find(|m| m.material_id == "finish-quarter")
        .unwrap();
    close(consumption.raw_square_feet, 4. * 24.25 * 30.25 / 144.);
    let hardwood = |r: &ReportSource| {
        r.calculations()
            .unwrap()
            .estimate
            .materials
            .iter()
            .find(|m| m.material_id == "poplar")
            .unwrap()
            .finished_board_feet
    };
    // Four full-height hardwood stiles gain 1/4 x 30 x 3/4 inch each.
    close(
        hardwood(&r) - hardwood(&before),
        4. * 0.25 * 30. * 0.75 / 144.,
    );
    assert_eq!(
        skins(&before, "a").len(),
        0,
        "held source must retain old assembly"
    );
    // Removing an earlier face must not renumber the remaining right panel.
    let right = skins(&r, "a")[1];
    let right_alias = r.aliases().part(&right.id, 1).unwrap();
    let mut next = s.project().clone();
    select(&mut next, "a", false, true);
    accept(&mut s, next);
    let reduced = s.report_source();
    assert_eq!(skins(&reduced, "a").len(), 1);
    assert_eq!(skins(&reduced, "a")[0].id, right.id);
    assert_eq!(reduced.aliases().part(&right.id, 1), Some(right_alias));
    let mut next = s.project().clone();
    select(&mut next, "a", true, true);
    accept(&mut s, next);
    let restored = s.report_source();
    for panel in panels {
        assert_eq!(part(&restored, &panel.id), panel);
        assert_eq!(
            restored.aliases().part(&panel.id, 1),
            r.aliases().part(&panel.id, 1)
        );
    }
}

#[test]
fn finished_extents_reject_wall_and_neighbor_conflicts_without_moving_cabinets() {
    for conflict in ["left-bound", "right-bound", "neighbor", "appliance"] {
        let mut p = fixture();
        select(&mut p, "a", false, false);
        if conflict == "left-bound" {
            p.cabinet_mut("a").unwrap().offset = Length::ZERO;
        }
        if conflict == "right-bound" {
            p.rooms[0].runs[0].length = n("42");
        }
        if conflict == "neighbor" {
            let mut b = p.cabinet("a").unwrap().2.clone();
            b.id = "b".into();
            b.sections[0].id = new_id("section");
            b.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
            b.offset = n("42");
            p.rooms[0].runs[0].cabinets.push(b);
        }
        if conflict == "appliance" {
            let run = &mut p.rooms[0].runs[0];
            let mut appliance =
                sawdraft::appliances::preset(ApplianceKind::Refrigerator, run, 0, n("42"));
            appliance.width = n("30");
            appliance.depth = n("30");
            appliance.height = n("84");
            appliance.body_width = Some(n("30"));
            appliance.body_depth = Some(n("30"));
            appliance.body_height = Some(n("84"));
            appliance.clearance_left = Some(Length::ZERO);
            appliance.clearance_right = Some(Length::ZERO);
            appliance.clearance_top = Some(Length::ZERO);
            appliance.clearance_back = Some(Length::ZERO);
            appliance.mount_height = Length::ZERO;
            run.appliance_openings.push(appliance);
        }
        let mut s = Session::new(p);
        let before = s.project().clone();
        assert!(
            s.validate_change(&s.preview_project(before.clone()))
                .is_ok(),
            "invalid initial fit fixture: {conflict}"
        );
        let mut next = before.clone();
        select(
            &mut next,
            "a",
            conflict == "left-bound",
            conflict != "left-bound",
        );
        let preview = s.preview_project(next);
        assert_eq!(
            preview.project().cabinet("a").unwrap().2.offset,
            before.cabinet("a").unwrap().2.offset
        );
        assert_eq!(preview.project().cabinet("a").unwrap().2.width, n("30"));
        if conflict == "neighbor" {
            assert_eq!(preview.project().cabinet("b").unwrap().2.offset, n("42"));
        }
        assert!(
            s.validate_change(&preview).is_err(),
            "finished side extent must reject {conflict}"
        );
        assert!(s.apply(preview).is_err());
        assert_eq!(s.project(), &before);
    }
    // Exact final fit succeeds: trim stock must not expand installation bounds.
    let mut p = fixture();
    p.rooms[0].runs[0].length = n("30 1/2");
    p.cabinet_mut("a").unwrap().offset = n("1/4");
    select(&mut p, "a", false, false);
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    select(&mut next, "a", true, true);
    accept(&mut s, next);
    assert_eq!(bounds(&s.report_source(), "a").x, Length::ZERO);
    assert_eq!(bounds(&s.report_source(), "a").width, n("30 1/2"));
    // Opposing row mirrors physical left/right without changing saved offsets.
    let mut p = fixture();
    p.rooms[0].runs[0].kind = RunKind::Island;
    p.cabinet_mut("a").unwrap().row = 1;
    select(&mut p, "a", false, false);
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    select(&mut next, "a", true, false);
    accept(&mut s, next);
    let z = bounds(&s.report_source(), "a");
    assert_eq!(z.x, n("138")); // 180 - 12 - 30; physical left grows run-right.
    assert_eq!(z.width, n("30 1/4"));
}

#[test]
fn legacy_applied_treatments_require_explicit_replacement_and_never_double_cover() {
    for treatment in [Surface::PlainPanel, Surface::DecorativePanel] {
        let mut p = fixture();
        select(&mut p, "a", false, false);
        p.cabinet_mut("a").unwrap().surfaces.left = treatment;
        p.cabinet_mut("a").unwrap().surfaces.panel_material = Some("ply14".into());
        let mut s = Session::new(p);
        let before = s.project().clone();
        let mut next = before.clone();
        select(&mut next, "a", true, false);
        let preview = s.preview_project(next);
        assert!(
            !preview.blocking_errors().is_empty(),
            "legacy applied treatment must block a second covering"
        );
        let message = preview.blocking_errors().join(" ").to_lowercase();
        assert!(
            message.contains("left")
                && (message.contains("panel") || message.contains("treatment")),
            "{message}"
        );
        assert!(s.apply(preview).is_err());
        assert_eq!(s.project(), &before);
        // Replacing the legacy choice explicitly in the same buffered edit is
        // unambiguous; keeping it may never be interpreted as replacement.
        let mut next = before.clone();
        next.cabinet_mut("a").unwrap().surfaces.left = Surface::Unfinished;
        select(&mut next, "a", true, false);
        accept(&mut s, next);
        let r = s.report_source();
        assert_eq!(skins(&r, "a").len(), 1);
        assert!(
            !r.design()
                .parts
                .iter()
                .any(|p| p.role == "applied-panel" || p.id.starts_with("a/end-left"))
        );
    }
    let mut p = fixture();
    p.cabinet_mut("a").unwrap().surfaces.left = Surface::FinishedCarcass;
    select(&mut p, "a", false, false);
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    select(&mut next, "a", true, false);
    accept(&mut s, next);
    assert_eq!(skins(&s.report_source(), "a").len(), 1);
    assert_eq!(
        s.project().cabinet("a").unwrap().2.surfaces.left,
        Surface::FinishedCarcass
    );
}

#[test]
fn repeated_edits_reopen_and_started_part_review_keep_original_physical_work() {
    let mut p = fixture();
    select(&mut p, "a", false, false);
    let mut s = Session::new(p);
    s.record_part_quantities("a/frame-left", 1, 0).unwrap();
    let stile_record = s.project().progress["a/frame-left"].clone();
    let mut next = s.project().clone();
    select(&mut next, "a", true, true);
    let preview = s.preview_project(next);
    let impact = preview
        .impacts()
        .iter()
        .find(|i| i.part_id == "a/frame-left")
        .expect("widening a started stile must enter physical change review");
    assert_eq!(impact.before, *stile_record.original.as_ref().unwrap());
    assert_eq!(impact.after.as_ref().unwrap().finished_width, n("1 3/4"));
    s.apply(preview).unwrap();
    let first = s.report_source();
    let panel = skins(&first, "a")[0].clone();
    let alias = first.aliases().part(&panel.id, 1).unwrap().to_owned();
    s.record_part_quantities(&panel.id, 1, 0).unwrap();
    let panel_record = s.project().progress[&panel.id].clone();
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().material =
        PlywoodChoice::MaterialId("finish-measured".into());
    let preview = s.preview_project(next);
    let impact = preview
        .impacts()
        .iter()
        .find(|i| i.part_id == panel.id)
        .unwrap();
    assert_eq!(impact.before, panel);
    assert_eq!(impact.state, BuildState::Cut);
    assert_eq!(impact.after.as_ref().unwrap().thickness, n("3/16"));
    s.apply(preview).unwrap();
    for index in 0..3 {
        let mut next = s.project().clone();
        next.name = format!("Repeated accepted edit {index}");
        accept(&mut s, next);
        let r = s.report_source();
        assert_eq!(bounds(&r, "a").width, n("30 3/8"));
        assert_eq!(r.project().cabinet("a").unwrap().2.width, n("30"));
        assert_eq!(skins(&r, "a").len(), 2);
        assert_eq!(r.aliases().part(&panel.id, 1), Some(alias.as_str()));
        assert_eq!(s.project().progress[&panel.id], panel_record);
        assert_eq!(s.project().progress["a/frame-left"], stile_record);
    }
    let revision = s.project().revision;
    let unchanged = s.project().clone();
    accept(&mut s, unchanged);
    assert_eq!(
        s.project().revision,
        revision,
        "no-op preparation must not accumulate changes"
    );
    // Undo names and then the measured-material edit; physical facts survive both directions.
    for _ in 0..4 {
        assert!(s.undo());
    }
    assert_eq!(bounds(&s.report_source(), "a").width, n("30 1/2"));
    assert_eq!(s.project().progress[&panel.id], panel_record);
    for _ in 0..4 {
        assert!(s.redo());
    }
    assert_eq!(bounds(&s.report_source(), "a").width, n("30 3/8"));
    assert!(
        s.record_part_quantities(&panel.id, 1, 1).is_err(),
        "changed skin must not inherit certification of cut stock"
    );
    assert!(
        s.project()
            .build_history
            .iter()
            .any(|h| h.part_id == panel.id && h.before == panel && h.cut_quantity == Some(1))
    );
    let path = std::env::temp_dir().join(format!("side-finish-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    drop(s);
    let reopened = Session::open_owned(&path).unwrap();
    let r = reopened.report_source();
    assert_eq!(bounds(&r, "a").width, n("30 3/8"));
    assert_eq!(r.aliases().part(&panel.id, 1), Some(alias.as_str()));
    assert_eq!(reopened.project().progress[&panel.id], panel_record);
    assert_eq!(reopened.project().progress["a/frame-left"], stile_record);
    assert_eq!(skins(&first, "a")[0].thickness, n("1/4"));
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
