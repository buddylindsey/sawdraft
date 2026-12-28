//! #83: cabinet back finishes cap selected side skins at the actual rear.
//! Expected extents are drawn from the case faces and actual finish thickness.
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

fn back_part(r: &ReportSource) -> Option<&Part> {
    r.design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "a" && p.id == "a/finish-back")
}

#[test]
fn fitted_back_caps_zero_one_or_two_sides_using_case_insets() {
    // For each inset, the back spans the actual rear case width plus only the
    // selected side skins: [IL - left*T, 30 - IR + right*T].
    for (il, ir, left, right, expected_x, expected_width) in [
        ("0", "0", false, false, "0", "30"),
        ("0", "0", true, false, "-1/4", "30 1/4"),
        ("0", "0", true, true, "-1/4", "30 1/2"),
        ("1/4", "1/2", true, false, "0", "29 1/2"),
        ("1/4", "1/2", true, true, "0", "29 3/4"),
    ] {
        let mut p = fixture("1/4");
        p.profiles[0].case_inset_left = n(il);
        p.profiles[0].case_inset_right = n(ir);
        let mut s = Session::new(p);
        let mut next = s.project().clone();
        select(&mut next, left, right, true);
        accept(&mut s, next);
        let r = s.report_source();
        let backs: Vec<_> = r
            .design()
            .parts
            .iter()
            .filter(|part| part.id == "a/finish-back")
            .collect();
        assert_eq!(
            backs.len(),
            1,
            "selected back emits exactly one physical back panel"
        );
        assert_eq!(backs[0].origin[0], n(expected_x));
        assert_eq!(backs[0].finished_width, n(expected_width));
    }
}

#[test]
fn actual_back_thickness_meets_side_ends_and_preserves_structural_back_and_rails() {
    let p = fixture("3/16");
    let mut s = Session::new(p.clone());
    let before = s.report_source();
    let structural: Vec<_> = before
        .design()
        .parts
        .iter()
        .filter(|part| {
            part.cabinet_id == "a" && (part.role == "back" || part.role.contains("rail"))
        })
        .cloned()
        .collect();
    let mut next = s.project().clone();
    select(&mut next, true, true, true);
    accept(&mut s, next);
    let r = s.report_source();
    let back = back_part(&r).expect("selected cabinet back must become a real part");
    assert_eq!(
        back.thickness,
        n("3/16"),
        "rear fit uses measured stock thickness"
    );
    assert_eq!(back.axes, [Axis::X, Axis::Z]);
    assert_eq!(back.origin[0], n("-3/16"));
    assert_eq!(back.finished_width, n("30 3/8"));
    for side_id in ["a/finish-left", "a/finish-right"] {
        let side = r
            .design()
            .parts
            .iter()
            .find(|part| part.id == side_id)
            .unwrap();
        // Local rear is Y=0; the cap meets the side rear edge from outside.
        assert_eq!(back.origin[1] + back.thickness, side.origin[1]);
        assert_eq!(side.origin[1], Length::ZERO);
        assert_eq!(side.finished_width, n("24"));
    }
    for old in structural {
        assert_eq!(
            r.design().parts.iter().find(|part| part.id == old.id),
            Some(&old)
        );
    }
    assert_eq!(r.project().cabinet("a").unwrap().2.width, n("30"));
    assert_eq!(r.design().openings, before.design().openings);
    assert_eq!(r.design().hardware, before.design().hardware);
    assert_eq!(
        placement::envelope(
            r.project(),
            r.project().cabinet("a").unwrap().1,
            r.project().cabinet("a").unwrap().2
        )
        .width,
        n("30 3/8")
    );
}

#[test]
fn back_is_one_vertical_grain_trimmed_part_and_enters_captured_stock_demand() {
    let mut s = Session::new(fixture("1/4"));
    let mut next = s.project().clone();
    select(&mut next, true, true, true);
    accept(&mut s, next);
    let r = s.report_source();
    let backs: Vec<_> = r
        .design()
        .parts
        .iter()
        .filter(|part| part.id == "a/finish-back")
        .collect();
    assert_eq!(backs.len(), 1);
    let back = backs[0];
    assert_eq!(
        (back.finished_width, back.finished_length),
        (n("30 1/2"), n("30"))
    );
    assert_eq!(
        (back.width, back.length),
        (n("30 3/4"), n("30 1/4")),
        "trim is added once per edge"
    );
    assert_eq!(
        back.grain,
        Grain::AlongLength,
        "installed cabinet height is the grain axis"
    );
    assert!(!back.allow_rotation);
    assert_eq!(back.quantity, 1);
    let calc = r.calculations().unwrap();
    let cuts: Vec<_> = calc
        .cuts
        .sheets
        .iter()
        .flat_map(|sheet| &sheet.placements)
        .filter(|cut| cut.part_id == back.id)
        .collect();
    assert_eq!(
        cuts.len(),
        1,
        "raw back blank appears once in captured cut demand"
    );
    assert_eq!((cuts[0].width, cuts[0].length), (back.width, back.length));
    assert!(!cuts[0].rotated);
    assert!(
        calc.estimate
            .materials
            .iter()
            .any(|m| m.material_id == "finish" && m.raw_square_feet >= 30.75 * 30.25 / 144.)
    );
    let alias = r.aliases().part(&back.id, 1).unwrap();
    let mut next = s.project().clone();
    select(&mut next, true, true, false);
    accept(&mut s, next);
    assert!(back_part(&s.report_source()).is_none());
    let mut next = s.project().clone();
    select(&mut next, true, true, true);
    accept(&mut s, next);
    let restored = s.report_source();
    assert_eq!(back_part(&restored), Some(back));
    assert_eq!(restored.aliases().part(&back.id, 1), Some(alias));
}

#[test]
fn started_back_material_change_keeps_history_through_undo_save_and_reopen() {
    let mut s = Session::new(fixture("1/4"));
    let mut next = s.project().clone();
    select(&mut next, true, true, true);
    accept(&mut s, next);
    let back = back_part(&s.report_source())
        .expect("selected finish back must exist before recording physical work")
        .clone();
    let alias = s
        .report_source()
        .aliases()
        .part(&back.id, 1)
        .unwrap()
        .to_owned();
    s.record_part_quantities(&back.id, 1, 0).unwrap();
    let cut_record = s.project().progress[&back.id].clone();
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().material =
        PlywoodChoice::MaterialId("finish-measured".into());
    let preview = s.preview_project(next);
    let impact = preview
        .impacts()
        .iter()
        .find(|impact| impact.part_id == back.id)
        .expect("changing actual back thickness reviews started physical work");
    assert_eq!(impact.before, back);
    assert_eq!(impact.state, BuildState::Cut);
    assert_eq!(impact.after.as_ref().unwrap().thickness, n("3/16"));
    s.apply(preview).unwrap();
    assert_eq!(s.project().progress[&back.id], cut_record);
    assert!(s.undo());
    assert_eq!(back_part(&s.report_source()), Some(&back));
    assert!(s.redo());
    let changed = back_part(&s.report_source()).unwrap().clone();
    assert_eq!(changed.thickness, n("3/16"));
    let path =
        std::env::temp_dir().join(format!("cabinet-back-finish-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    drop(s);
    let reopened = Session::open_owned(&path).unwrap();
    assert_eq!(back_part(&reopened.report_source()), Some(&changed));
    assert_eq!(
        reopened.report_source().aliases().part(&back.id, 1),
        Some(alias.as_str())
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
