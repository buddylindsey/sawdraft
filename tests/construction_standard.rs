use sawdraft::{
    application::{Session, part_fingerprint},
    build_packet::BuildPacket,
    construction, cutting, defaults, engine, estimate,
    measure::Length,
    model::*,
    persistence,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(kind: CabinetKind) -> (Project, String) {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Build standard", RunKind::Wall);
    r.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(kind, "Walnut cabinet");
    c.width = n("36");
    if kind == CabinetKind::Upper {
        c.mount_height = n("54");
    }
    let id = c.id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    (p, id)
}
fn part<'a>(d: &'a Design, id: &str, suffix: &str) -> &'a Part {
    d.parts
        .iter()
        .find(|p| p.cabinet_id == id && p.id.ends_with(suffix))
        .unwrap()
}
#[test]
fn base_and_upper_use_between_side_panels_and_four_inch_rails_behind_back() {
    for kind in [CabinetKind::Base, CabinetKind::Upper] {
        let (mut p, id) = fixture(kind);
        // Independently worked 36-inch box with actual 3/4 stock, not nominal rounding.
        p.materials
            .iter_mut()
            .find(|m| m.id == "diy-ply34")
            .unwrap()
            .thickness = n("3/4");
        p.profiles[0].back_setback = n("3/4");
        let s = Session::new(p);
        let d = s.design();
        let b = part(d, &id, "case-bottom");
        assert_eq!(b.finished_width, n("34 1/2"));
        assert_eq!(b.origin[0], n("3/4"));
        assert_eq!(b.origin[2], Length::ZERO);
        assert!(
            b.machining
                .iter()
                .any(|m| m.kind == "pocket_holes" && m.face == "underside")
        );
        let side = part(d, &id, "case-left");
        assert!(!side.machining.iter().any(|m| m.kind == "rabbet"));
        let back = part(d, &id, "case-back");
        assert_eq!(back.origin[1], n("3/4"));
        assert_eq!(back.finished_width, n("35"));
        let rails: Vec<_> = d
            .parts
            .iter()
            .filter(|p| {
                p.cabinet_id == id
                    && (p.role == "mounting-rail"
                        || p.id.ends_with("brace-rear-upper")
                        || p.id.ends_with("brace-rear-lower"))
            })
            .collect();
        assert_eq!(rails.len(), 2);
        for rail in rails {
            assert_eq!(rail.origin[1], Length::ZERO);
            assert_eq!(rail.assembled_thickness() + rail.origin[1], back.origin[1]);
            assert_eq!(rail.finished_length, n("4"));
        }
        if kind == CabinetKind::Upper {
            assert_eq!(part(d, &id, "case-top").finished_width, n("34 1/2"));
            assert!(
                part(d, &id, "case-top")
                    .machining
                    .iter()
                    .any(|m| m.kind == "pocket_holes" && m.face == "top")
            );
            assert_eq!(side.finished_length, n("36"));
        } else {
            assert_eq!(
                d.parts
                    .iter()
                    .filter(|p| p.cabinet_id == id && p.role == "brace")
                    .count(),
                4
            );
            assert!(
                d.parts
                    .iter()
                    .any(|p| p.cabinet_id == id && p.role == "platform")
            );
        }
    }
}
#[test]
fn new_defaults_share_nominal_three_quarter_case_and_drawer_stock_with_compatible_f_runner() {
    let (p, id) = fixture(CabinetKind::Base);
    let profile = p.profile(p.cabinet(&id).unwrap().2).unwrap();
    assert_eq!(profile.recipe, ConstructionRecipe::Diy2026);
    assert_eq!(profile.case_material, profile.drawer_material);
    assert_eq!(
        p.material(&profile.drawer_material).unwrap().thickness,
        n("23/32")
    );
    assert_eq!(profile.front_frame_width, n("2 1/4"));
    assert_eq!(profile.frame_width, n("1 1/2"));
    assert_eq!(profile.front_tenon, n("3/8"));
    let s = Session::new(p);
    assert!(
        s.design()
            .parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| p.ready)
    );
    let o = &s.design().openings[0];
    assert_eq!(o.drawer_inside_width, Some(n("33") - Length::mm(49, 1)));
    assert_eq!(
        o.drawer_outside_width,
        Some(n("33") - Length::mm(49, 1) + n("23/16"))
    );
    assert!(
        s.design()
            .parts
            .iter()
            .filter(|p| p.role == "drawer-bottom")
            .all(|p| p.thickness == n("1/2"))
    );
    assert!(
        !s.design()
            .parts
            .iter()
            .flat_map(|p| &p.machining)
            .any(|m| m.kind == "bore" && m.note.contains("Rear hook")),
        "F hook holes use physical template, not an unverified X coordinate"
    );
}
#[test]
fn f_runner_does_not_round_nineteen_point_zero_five_mm_into_nineteen() {
    let (mut p, id) = fixture(CabinetKind::Base);
    let mut wall = p.material("diy-ply34").unwrap().clone();
    wall.id = "drawer-measured".into();
    wall.thickness = Length::mm(19, 1);
    p.materials.push(wall);
    p.profiles[0].drawer_material = "drawer-measured".into();
    let d = engine::calculate(&p);
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| p.ready)
    );
    assert_eq!(
        d.openings[0].drawer_outside_width,
        Some(n("33") - Length::mm(11, 1))
    );
    p.materials
        .iter_mut()
        .find(|m| m.id == "drawer-measured")
        .unwrap()
        .thickness = n("3/4");
    let d = engine::calculate(&p);
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| !p.ready)
    );
    assert!(part(&d, &id, "case-bottom").ready);
}
#[test]
fn floating_panels_spacers_and_pending_bolts_have_coherent_raw_and_finished_sizes() {
    let (mut p, id) = fixture(CabinetKind::Base);
    let c = p.cabinet_mut(&id).unwrap();
    c.sections[0].fronts = vec![
        Front::new(FrontKind::Drawer),
        Front::new(FrontKind::DoorPair),
    ];
    c.sections[0].fronts[0].height = Some(n("6"));
    c.sections[0].fronts[0].id = "shared".into();
    c.sections[0].fronts[1].id = "shared-door".into();
    let mut s = Session::new(p);
    let door = s
        .design()
        .parts
        .iter()
        .find(|p| p.id.contains("shared-door/") && p.role == "front-stile")
        .unwrap()
        .clone();
    assert!(!construction::prototype_front_part(s.project(), &door));
    s.mark_progress(&door.id, BuildState::Assembled).unwrap();
    let d = s.design();
    let spacer = part(d, &id, "pull-spacer");
    let panel = d
        .parts
        .iter()
        .find(|p| p.name == "drawer front panel")
        .unwrap();
    assert_eq!(panel.finished_length, n("3 11/16")); // 6 - 2*1.5 + 2*.375 - .0625
    assert_eq!(spacer.assembled_thickness(), Length::mm(187, 20));
    assert_eq!(spacer.thickness, n("3/4"));
    assert!(spacer.ready);
    assert_eq!(spacer.finished_width, n("2"));
    assert!(
        spacer
            .machining
            .iter()
            .any(|m| m.kind == "plane_thickness" && m.depth == n("3/4") - Length::mm(187, 20))
    );
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "front_attachment_prototype")
    );
    assert_eq!(
        construction::pending_fasteners(s.project(), d)
            .iter()
            .map(|r| r.1)
            .sum::<u32>(),
        2
    );
    let raw = spacer.clone();
    s.mark_progress(&raw.id, BuildState::Cut).unwrap();
    let before = s.project().clone();
    assert!(s.mark_progress(&id, BuildState::Assembled).is_err());
    assert_eq!(s.project(), &before);
    assert!(s.record_part_quantities(&raw.id, 1, 1).is_err());
    let loaded = persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(loaded.progress[&raw.id].fingerprint, part_fingerprint(&raw));
    let doc = persistence::cabinet_document(s.project(), &id).unwrap();
    assert_eq!(
        doc,
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap()
    );
    let cuts = cutting::optimize(s.project(), s.design());
    let costs = estimate::estimate(s.project(), s.design(), &cuts);
    assert!(costs.purchase_total_cents.is_none());
    assert!(
        BuildPacket::new(
            s.project(),
            s.design(),
            &sawdraft::build_packet::AliasMap::new(s.project(), s.design())
        )
        .cabinet_sheets
        .iter()
        .flat_map(|s| &s.chunks)
        .any(|c| c.parts.iter().any(|p| p.part.id == raw.id))
    );
}
#[test]
fn side_mount_changes_width_without_undermount_machining_and_remains_honest_about_installation() {
    let (mut p, id) = fixture(CabinetKind::Base);
    p.cabinet_mut(&id).unwrap().slide_id = construction::SIDE_MOUNT.into();
    let s = Session::new(p);
    let o = &s.design().openings[0];
    assert_eq!(o.drawer_outside_width, Some(n("31 7/16")));
    assert_eq!(o.drawer_inside_width, Some(n("31 7/16") - n("23/16")));
    let note = &part(s.design(), &id, "box-bottom").notes;
    assert!(
        note.iter()
            .any(|n| n.contains("Outside drawer width 31 7/16")
                && n.contains("side-mount allowance 1 9/16")
                && n.contains("Inside width 30"))
    );
    for part in s
        .design()
        .parts
        .iter()
        .filter(|p| p.role.starts_with("drawer-"))
    {
        assert!(!part.ready);
        assert!(
            !part
                .machining
                .iter()
                .any(|m| matches!(m.kind.as_str(), "notch" | "bore" | "template"))
        );
    }
    assert!(
        s.design()
            .issues
            .iter()
            .any(|i| i.field == "drawer_machining" && i.message.contains("backing"))
    );
    let aliases = sawdraft::build_packet::AliasMap::new(s.project(), s.design());
    let packet = BuildPacket::new(s.project(), s.design(), &aliases);
    let checks = &packet.cabinet_sheets[0].local_checks;
    assert!(checks.iter().any(|c| c.contains("backing")));
    assert!(
        checks
            .iter()
            .any(|c| c.contains("prototype pending a physical test"))
    );
    let dir = std::env::temp_dir().join(new_id("side-mount-packet"));
    let source = s.report_source();
    let files = sawdraft::export::export_all(&source, &dir).unwrap();
    let report_name = format!("machining-reference-revision-{}.pdf", s.project().revision);
    let pdf = std::fs::read_to_string(
        files
            .iter()
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name == std::ffi::OsStr::new(&report_name))
            })
            .unwrap(),
    )
    .unwrap();
    assert!(pdf.contains("Side-mount slide: outside-width allowance 1 9/16 in"));
    assert!(!pdf.contains("Slide: inside-width deduction 0 mm"));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn explicit_recipe_adoption_preserves_identity_history_prices_and_old_geometry_until_apply() {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Old cabinets", RunKind::Wall);
    let c = Cabinet::preset(CabinetKind::Base, "Legacy");
    let id = c.id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    let mut s = Session::new(p);
    let original = part(s.design(), &id, "case-bottom").clone();
    s.mark_progress(&original.id, BuildState::Cut).unwrap();
    let before = s.project().clone();
    let next = construction::adopt(s.project(), &id).unwrap();
    assert_eq!(s.project(), &before);
    assert_eq!(next.cabinet(&id).unwrap().2.id, id);
    let preview = s.preview_project(next);
    assert!(preview.impacts().iter().any(|i| i.part_id == original.id));
    s.apply(preview).unwrap();
    assert_eq!(
        s.project().progress[&original.id],
        before.progress[&original.id]
    );
    assert_eq!(part(s.design(), &id, "case-bottom").id, original.id);
    assert!(s.undo());
    assert_eq!(part(s.design(), &id, "case-bottom"), &original);
    assert!(s.redo());
    let loaded = persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(&loaded, s.project());
    let old = include_str!("../examples/three-drawer.cabinet.json");
    let oldp = persistence::parse_project(old).unwrap();
    let current = engine::calculate(&oldp);
    let reopened = persistence::parse_project(&serde_json::to_string(&oldp).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_value(&current).unwrap(),
        serde_json::to_value(engine::calculate(&reopened)).unwrap()
    );
}

#[test]
fn adoption_namespaces_conflicting_catalogs_without_replacing_prices_or_selected_products() {
    let (mut p, id) = fixture(CabinetKind::Base);
    p.profiles[0].recipe = ConstructionRecipe::Legacy;
    p.materials
        .iter_mut()
        .find(|m| m.id == "diy-ply34")
        .unwrap()
        .thickness = n("11/16");
    p.stocks[0].price_cents = Some(12345);
    let h = p
        .hardware
        .iter_mut()
        .find(|h| h.id == construction::BLUM_F)
        .unwrap();
    h.price_cents = Some(9876);
    h.name = "My purchased runners".into();
    p.cabinet_mut(&id).unwrap().slide_id = construction::BLUM_F.into();
    let before = p.clone();
    let next = construction::adopt(&p, &id).unwrap();
    assert_eq!(p, before);
    for m in &before.materials {
        assert_eq!(next.material(&m.id), Some(m));
    }
    for h in &before.hardware {
        assert_eq!(next.hardware_item(&h.id), Some(h));
    }
    for stock in &before.stocks {
        assert!(next.stocks.contains(stock));
    }
    let c = next.cabinet(&id).unwrap().2;
    assert_eq!(c.slide_id, construction::BLUM_F);
    assert_ne!(next.profile(c).unwrap().case_material, "diy-ply34");
    assert_eq!(
        next.material(&next.profile(c).unwrap().case_material)
            .unwrap()
            .thickness,
        n("23/32")
    );
    let mut s = Session::new(p);
    let preview = s.preview_project(next);
    s.apply(preview).unwrap();
    assert!(
        s.design()
            .parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| p.ready)
    );
    persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
}

#[test]
fn pull_fixings_follow_the_selected_handle_without_inventing_a_drill_pattern() {
    let (mut p, id) = fixture(CabinetKind::Base);
    p.cabinet_mut(&id).unwrap().pull_id = Some("knob".into());
    let d = engine::calculate(&p);
    assert_eq!(
        construction::pending_fasteners(&p, &d)
            .iter()
            .map(|r| r.1)
            .sum::<u32>(),
        3
    );
    p.cabinet_mut(&id).unwrap().pull_id = Some(String::new());
    let d = engine::calculate(&p);
    assert!(construction::pending_fasteners(&p, &d).is_empty());
    assert!(d.issues.iter().any(|i| i.field == "pull_bolts"));
}

#[test]
fn persisted_progress_rejects_impossible_finished_thickness_and_custom_f_rules_remain_provisional()
{
    let (p, id) = fixture(CabinetKind::Base);
    let mut s = Session::new(p);
    let spacer = part(s.design(), &id, "pull-spacer").clone();
    s.mark_progress(&spacer.id, BuildState::Cut).unwrap();
    let mut bad = s.project().clone();
    let record = bad.progress.get_mut(&spacer.id).unwrap();
    let original = record.original.as_mut().unwrap();
    original.finished_thickness = Some(n("1"));
    record.fingerprint = part_fingerprint(original);
    assert!(persistence::parse_project(&serde_json::to_string(&bad).unwrap()).is_err());
    let mut p = s.project().clone();
    p.hardware
        .iter_mut()
        .find(|h| h.id == construction::BLUM_F)
        .unwrap()
        .slide
        .as_mut()
        .unwrap()
        .inside_width_deduction = Length::mm(48, 1);
    let d = engine::calculate(&p);
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| !p.ready)
    );
    assert!(part(&d, &id, "case-bottom").ready);
}

#[test]
fn captured_back_groove_and_top_braces_must_fit_their_actual_blanks() {
    let (mut p, id) = fixture(CabinetKind::Base);
    p.cabinet_mut(&id).unwrap().sections[0].fronts = vec![Front::new(FrontKind::Open)];
    let mut s = Session::new(p);
    let before = s.project().clone();
    for (setback, depth) in [("5", "24"), ("23/32", "8")] {
        let mut next = before.clone();
        next.profiles[0].back_setback = n(setback);
        next.cabinet_mut(&id).unwrap().depth = n(depth);
        let d = engine::calculate(&next);
        assert!(
            d.issues
                .iter()
                .any(|i| i.field == "joinery" && i.severity == Severity::Error)
        );
        assert!(!part(&d, &id, "brace-top-back").ready);
        assert!(!part(&d, &id, "case-back").ready);
        let preview = s.preview_project(next);
        assert!(s.apply(preview).is_err());
        assert_eq!(s.project(), &before);
    }
    let mut boundary = before;
    boundary.profiles[0].back_setback = n("3 3/4");
    let d = engine::calculate(&boundary);
    assert!(
        !d.issues
            .iter()
            .any(|i| i.field == "joinery" && i.severity == Severity::Error)
    );
    assert!(part(&d, &id, "brace-top-back").ready);
}
