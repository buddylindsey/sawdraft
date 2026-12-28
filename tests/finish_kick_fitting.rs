//! #81: independent kick coverings, exercised through accepted Session edits.
//! Coordinate oracle: rear Y=0; cabinet-front datum Y=24.25; finished
//! recess=4, so finished front=20.25 and quarter-skin structural front=20.
use sawdraft::{
    application::{PurchaseBasis, ReportSource, Session},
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
    let mut r = Run::new("Kick wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("180");
    r.fitting_allowance = Length::ZERO;
    r.platform.enabled = true;
    r.platform.height = n("4");
    r.platform.setback = n("4");
    r.platform.support_spacing = n("16");
    let mut c = Cabinet::preset(CabinetKind::Base, "Kick fixture");
    c.id = "a".into();
    c.offset = n("12");
    c.width = n("30");
    c.height = n("34");
    c.depth = n("24 1/4");
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    r.cabinets = vec![c];
    p.rooms[0].runs = vec![r];
    for (id, actual) in [("finish-quarter", "1/4"), ("finish-measured", "3/16")] {
        let mut m = p.material("ply14").unwrap().clone();
        m.id = id.into();
        m.name = format!("Walnut kick {id}");
        m.nominal = "1/4".into();
        m.thickness = n(actual);
        m.rough_thickness = n(actual);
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
    select(&mut p, "a", false, false, false);
    sawdraft::layout::materialize_platforms(&mut p);
    p
}
fn select(p: &mut Project, id: &str, front: bool, left: bool, right: bool) {
    let mode = |yes| {
        if yes {
            FinishFaceMode::Cover
        } else {
            FinishFaceMode::LeaveUncovered
        }
    };
    p.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: mode(false),
            right: mode(false),
            back: mode(false),
        },
        base_faces: FinishBaseFaces {
            front: mode(front),
            left: mode(left),
            right: mode(right),
            back: mode(false),
        },
        ..Default::default()
    });
}
fn accept(s: &mut Session, p: Project) {
    let before = s.project().clone();
    let preview = s.preview_project(p);
    assert_eq!(s.project(), &before, "preview mutated accepted project");
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
fn skins<'a>(r: &'a ReportSource, owner: &str) -> Vec<&'a Part> {
    r.design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == owner && p.material_id.starts_with("finish-"))
        .collect()
}
fn part<'a>(r: &'a ReportSource, id: &str) -> &'a Part {
    r.design().parts.iter().find(|p| p.id == id).unwrap()
}
fn rail<'a>(r: &'a ReportSource, face: &str) -> &'a Part {
    r.design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "a" && p.role == "platform" && p.name.contains(face))
        .unwrap()
}
fn size(p: &Part) -> [Length; 3] {
    let mut v = [p.assembled_thickness(); 3];
    for (a, d) in p.axes.iter().zip([p.finished_width, p.finished_length]) {
        v[match a {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }] = d;
    }
    v
}
fn skin_at<'a>(r: &'a ReportSource, owner: &str, origin: [Length; 3]) -> &'a Part {
    skins(r, owner)
        .into_iter()
        .find(|p| p.origin == origin)
        .expect("selected kick face must have its independently fitted origin")
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "expected {b}, got {a}");
}

#[test]
fn fitted_front_and_returns_preserve_finished_recess_and_box() {
    for (front, left, right, material, t, plane) in [
        (true, false, false, "finish-quarter", "1/4", "20"),
        (true, true, false, "finish-quarter", "1/4", "20"),
        (true, false, true, "finish-quarter", "1/4", "20"),
        (true, true, true, "finish-quarter", "1/4", "20"),
        (true, true, true, "finish-measured", "3/16", "20 1/16"),
        (false, true, true, "finish-quarter", "1/4", "20 1/4"),
    ] {
        let mut p = fixture();
        p.finish_panels.as_mut().unwrap().material = PlywoodChoice::MaterialId(material.into());
        let mut s = Session::new(p);
        let before = s.report_source();
        let mut next = s.project().clone();
        select(&mut next, "a", front, left, right);
        accept(&mut s, next);
        let r = s.report_source();
        assert_eq!(
            skins(&r, "a").len(),
            usize::from(front) + usize::from(left) + usize::from(right),
            "selected kick faces must emit real fitted parts"
        );
        let t = n(t);
        let plane = n(plane);
        assert_eq!(
            rail(&r, "front rail").origin,
            [Length::ZERO, plane - n("3/4"), -n("4")]
        );
        assert_eq!(rail(&r, "rear rail"), rail(&before, "rear rail"));
        for old in &before.design().parts {
            let new = part(&r, &old.id);
            if old.role != "platform" {
                assert_eq!(new, old, "cabinet part {} changed", old.id);
            } else if old.name.contains("cross support") {
                assert_eq!(new.finished_length, plane - n("1 1/2"));
                assert_eq!(
                    new.length,
                    old.length - if front { t } else { Length::ZERO }
                );
                assert_eq!(new.origin, old.origin);
            }
        }
        if front {
            let x = if left { -t } else { Length::ZERO };
            let f = skin_at(&r, "a", [x, plane, -n("4")]);
            assert_eq!(
                size(f),
                [
                    n("30")
                        + if left { t } else { Length::ZERO }
                        + if right { t } else { Length::ZERO },
                    t,
                    n("4")
                ]
            );
            assert_eq!(n("24 1/4") - (f.origin[1] + t), n("4"));
        }
        for (selected, x) in [(left, -t), (right, n("30"))] {
            if selected {
                let side = skin_at(&r, "a", [x, Length::ZERO, -n("4")]);
                assert_eq!(
                    size(side),
                    [t, plane, n("4")],
                    "return ends at structural front, not finished front and not one thickness short of it"
                );
            }
        }
        assert_eq!(r.design().openings, before.design().openings);
        assert_eq!(r.design().hardware, before.design().hardware);
        let old = before.project().cabinet("a").unwrap().2;
        let new = r.project().cabinet("a").unwrap().2;
        assert_eq!(
            (new.width, new.height, new.depth, new.offset),
            (old.width, old.height, old.depth, old.offset)
        );
        assert_eq!(
            r.project().rooms[0].runs[0].platform_spans,
            before.project().rooms[0].runs[0].platform_spans
        );
    }
}

#[test]
fn adjacent_owners_have_separate_labels_raw_horizontal_grain_and_combined_buying() {
    let mut p = fixture();
    let mut b = p.cabinet("a").unwrap().2.clone();
    b.id = "b".into();
    b.offset = n("42");
    b.sections[0].id = new_id("section");
    b.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    p.rooms[0].runs[0].cabinets.push(b);
    p.rooms[0].runs[0].platform_spans = None;
    sawdraft::layout::materialize_platforms(&mut p);
    p.profiles[0].edge_allowance = n("1/8");
    p.cutting.kerf = Length::ZERO;
    p.cutting.trim = Length::ZERO;
    p.cutting.use_offcuts = false;
    let mut s = Session::new(p);
    let before = s.report_source();
    let mut next = s.project().clone();
    select(&mut next, "a", true, true, false);
    select(&mut next, "b", true, false, true);
    accept(&mut s, next);
    let r = s.report_source();
    let panels = [skins(&r, "a"), skins(&r, "b")].concat();
    assert_eq!(
        panels.len(),
        4,
        "independent bases need two fronts and two selected returns"
    );
    let mut aliases = std::collections::BTreeSet::new();
    for p in &panels {
        assert_eq!(p.quantity, 1);
        assert!(p.ready);
        assert!(p.shared_with.is_empty());
        assert_eq!(p.thickness, n("1/4"));
        assert_eq!(p.width, p.finished_width + n("1/4"));
        assert_eq!(p.length, p.finished_length + n("1/4"));
        assert!(!p.allow_rotation);
        let grain_axis = match p.grain {
            Grain::AlongLength => p.axes[1],
            Grain::Any => panic!("kick grain must be horizontal"),
        };
        let horizontal = if size(p)[1] == n("1/4") {
            Axis::X
        } else {
            Axis::Y
        };
        assert_eq!(grain_axis, horizontal);
        let alias = r.aliases().part(&p.id, 1).unwrap();
        assert!(alias.starts_with(r.aliases().cabinet(&p.cabinet_id).unwrap()));
        assert!(
            aliases.insert(alias.to_owned()),
            "each owner/face needs a distinct alias"
        );
        assert!(
            !alias
                .rsplit('-')
                .next()
                .unwrap()
                .strip_prefix('P')
                .is_some_and(|s| s.chars().all(|c| c.is_ascii_digit())),
            "alias must name its kick face: {alias}"
        );
    }
    let calc = r.calculations().unwrap();
    let sheets: Vec<_> = calc
        .cuts
        .sheets
        .iter()
        .filter(|s| s.material_id == "finish-quarter")
        .collect();
    assert_eq!(sheets.len(), 1); // Four 4.25-inch high rows fit, longest grain span 30.5 < 96.
    let cuts: Vec<_> = sheets.iter().flat_map(|s| &s.placements).collect();
    assert_eq!(cuts.len(), 4);
    for p in &panels {
        let cut = cuts.iter().find(|c| c.part_id == p.id).unwrap();
        assert_eq!((cut.width, cut.length), (p.width, p.length));
        assert!(!cut.rotated);
        assert!(!calc.cuts.exclusions.iter().any(|e| e.part_id == p.id));
    }
    let lines: Vec<_> = calc
        .estimate
        .lines
        .iter()
        .filter(|l| l.id == "offer-finish-quarter")
        .collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].purchase_quantity, 1);
    assert_eq!(lines[0].purchase_cost_cents, Some(5000));
    let m = calc
        .estimate
        .materials
        .iter()
        .find(|m| m.material_id == "finish-quarter")
        .unwrap();
    close(m.raw_square_feet, 2. * (30.5 + 20.25) * 4.25 / 144.);
    // Three supports per 30-inch owner at max 16-inch spacing. All six
    // lose 1/4 inch of length; their raw height includes 1/8 per edge.
    let supports: Vec<_> = r
        .design()
        .parts
        .iter()
        .filter(|p| p.role == "platform" && p.name.contains("cross support"))
        .collect();
    assert_eq!(supports.len(), 6);
    for p in &supports {
        assert_eq!((p.finished_width, p.finished_length), (n("4"), n("18 1/2")));
        assert_eq!((p.width, p.length), (n("4 1/4"), n("18 3/4")));
        let placed: Vec<_> = calc
            .cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .filter(|c| c.part_id == p.id)
            .collect();
        assert_eq!(
            placed.len(),
            1,
            "changed structural stock must remain in cutting demand"
        );
        let (w, l) = if placed[0].rotated {
            (placed[0].length, placed[0].width)
        } else {
            (placed[0].width, placed[0].length)
        };
        assert_eq!((w, l), (p.width, p.length));
    }
    let case_id = &supports[0].material_id;
    let old_calcs = before.calculations().unwrap();
    let old_case = old_calcs
        .estimate
        .materials
        .iter()
        .find(|m| &m.material_id == case_id)
        .unwrap();
    let new_case = calc
        .estimate
        .materials
        .iter()
        .find(|m| &m.material_id == case_id)
        .unwrap();
    close(
        old_case.raw_square_feet - new_case.raw_square_feet,
        6. * 0.25 * 4.25 / 144.,
    );

    for id in ["a", "b"] {
        let scoped = r
            .with_scope("cabinet", id, id, PurchaseBasis::IndependentScope)
            .unwrap();
        assert_eq!(skins(&scoped, id).len(), 2);
        assert!(scoped.design().parts.iter().all(|p| p.cabinet_id == id));
        for p in skins(&scoped, id) {
            assert_eq!(scoped.aliases().part(&p.id, 1), r.aliases().part(&p.id, 1));
        }
        let scoped_calc = scoped.calculations().unwrap();
        close(
            scoped_calc
                .estimate
                .materials
                .iter()
                .find(|m| m.material_id == "finish-quarter")
                .unwrap()
                .raw_square_feet,
            (30.5 + 20.25) * 4.25 / 144.,
        );
    }
    assert!(skins(&before, "a").is_empty());
    let right = skin_at(&r, "b", [n("30"), Length::ZERO, -n("4")]);
    let mut next = s.project().clone();
    select(&mut next, "b", false, false, true);
    accept(&mut s, next);
    let reduced = s.report_source();
    assert_eq!(skins(&reduced, "b")[0].id, right.id);
    assert_eq!(
        reduced.aliases().part(&right.id, 1),
        r.aliases().part(&right.id, 1)
    );
    assert_eq!(skins(&reduced, "a"), skins(&r, "a"));
}

#[test]
fn impossible_finished_recess_rejects_without_losing_existing_state() {
    let mut p = fixture();
    // Structural depth before covering is 1 5/8: enough for two 3/4 rails.
    // The quarter skin leaves 1 3/8: rails alone need 1 1/2, so reject.
    p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0].depth = n("5 5/8");
    let mut s = Session::new(p);
    let before = s.report_source();
    assert!(
        s.preview_project(s.project().clone())
            .blocking_errors()
            .is_empty(),
        "shallow unskinned fixture must be valid"
    );
    let mut next = s.project().clone();
    select(&mut next, "a", true, true, true);
    let preview = s.preview_project(next);
    assert!(
        !preview.blocking_errors().is_empty(),
        "front skin consuming usable support depth must block the edit"
    );
    assert!(
        preview
            .design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error
                && (i.entity_id == "a"
                    || before.project().rooms[0].runs[0]
                        .platform_spans
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|b| b.id == i.entity_id))
                && {
                    let m = i.message.to_lowercase();
                    (m.contains("depth") || m.contains("setback") || m.contains("support"))
                        && (m.contains("cover") || m.contains("skin") || m.contains("finish"))
                }),
        "error must identify the affected base and explain the covering/depth conflict"
    );
    assert!(s.apply(preview).is_err());
    assert_eq!(s.project(), before.project());
    assert_eq!(s.report_source().design().parts, before.design().parts);
}

#[test]
fn installed_return_envelope_blocks_wall_crossing_and_cancel_is_read_only() {
    let mut p = fixture();
    p.cabinet_mut("a").unwrap().offset = Length::ZERO;
    p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0].offset = Length::ZERO;
    let mut s = Session::new(p);
    let before = s.report_source();
    let mut next = s.project().clone();
    select(&mut next, "a", true, true, false);
    let preview = s.preview_project(next);
    assert!(
        !preview.blocking_errors().is_empty(),
        "finished kick return extending beyond wall must block acceptance"
    );
    assert!(s.apply(preview).is_err());
    assert_eq!(s.project(), before.project());
    let mut next = s.project().clone();
    select(&mut next, "a", true, false, true);
    accept(&mut s, next);
    let r = s.report_source();
    let (_, run, c) = r.project().cabinet("a").unwrap();
    let envelope = placement::envelope(r.project(), run, c);
    assert_eq!(envelope.x, Length::ZERO);
    assert_eq!(
        envelope.width,
        n("30 1/4"),
        "installed envelope includes final return thickness, not trim blank"
    );
    let mut canceled = s.project().clone();
    select(&mut canceled, "a", false, false, false);
    drop(s.preview_project(canceled));
    assert_eq!(s.report_source().design().parts, r.design().parts);
    assert!(s.undo());
    assert_eq!(s.report_source().design().parts, before.design().parts);
    assert!(s.redo());
    assert_eq!(s.report_source().design().parts, r.design().parts);
}

#[test]
fn started_base_and_skin_changes_keep_physical_history_through_undo_and_reopen() {
    let mut s = Session::new(fixture());
    let before = s.report_source();
    let support = rail(&before, "cross support").clone();
    s.record_part_quantities(&support.id, 1, 0).unwrap();
    let support_record = s.project().progress[&support.id].clone();
    let mut next = s.project().clone();
    select(&mut next, "a", true, true, true);
    let preview = s.preview_project(next);
    let impact = preview
        .impacts()
        .iter()
        .find(|i| i.part_id == support.id)
        .expect("front covering must review the shortened started base support");
    assert_eq!(impact.before, support);
    assert_eq!(impact.after.as_ref().unwrap().finished_length, n("18 1/2"));
    s.apply(preview).unwrap();
    let first = s.report_source();
    let skin = skin_at(&first, "a", [-n("1/4"), n("20"), -n("4")]).clone();
    let alias = first.aliases().part(&skin.id, 1).unwrap().to_owned();
    s.record_part_quantities(&skin.id, 1, 0).unwrap();
    let skin_record = s.project().progress[&skin.id].clone();
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().material =
        PlywoodChoice::MaterialId("finish-measured".into());
    let preview = s.preview_project(next);
    let impact = preview
        .impacts()
        .iter()
        .find(|i| i.part_id == skin.id)
        .unwrap();
    assert_eq!(impact.before, skin);
    assert_eq!(impact.state, BuildState::Cut);
    assert_eq!(impact.after.as_ref().unwrap().thickness, n("3/16"));
    s.apply(preview).unwrap();
    for i in 0..2 {
        let mut next = s.project().clone();
        next.name = format!("Repeated edit {i}");
        accept(&mut s, next);
        assert_eq!(skins(&s.report_source(), "a").len(), 3);
        assert_eq!(
            rail(&s.report_source(), "front rail").origin[1],
            n("19 5/16")
        );
        assert_eq!(s.project().progress[&support.id], support_record);
        assert_eq!(s.project().progress[&skin.id], skin_record);
    }
    for _ in 0..3 {
        assert!(s.undo());
    }
    assert_eq!(part(&s.report_source(), &skin.id), &skin);
    assert_eq!(s.project().progress[&skin.id], skin_record);
    for _ in 0..3 {
        assert!(s.redo());
    }
    assert!(
        s.record_part_quantities(&skin.id, 1, 1).is_err(),
        "changed skin cannot inherit cut certification"
    );
    assert!(
        s.project()
            .build_history
            .iter()
            .any(|h| h.part_id == skin.id && h.before == skin && h.cut_quantity == Some(1))
    );
    let path = std::env::temp_dir().join(format!("kick-finish-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    drop(s);
    let reopened = Session::open_owned(&path).unwrap();
    let r = reopened.report_source();
    assert_eq!(r.aliases().part(&skin.id, 1), Some(alias.as_str()));
    assert_eq!(part(&r, &skin.id).thickness, n("3/16"));
    assert_eq!(reopened.project().progress[&skin.id], skin_record);
    assert_eq!(reopened.project().progress[&support.id], support_record);
    assert_eq!(
        part(&first, &skin.id),
        &skin,
        "held report must preserve captured fitted geometry"
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
