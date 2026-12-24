use sawdraft::{application, cutting, defaults, engine, estimate, measure::Length, model::*};
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    for offer in p.hardwood_purchasing.values_mut() {
        offer.mode = HardwoodMode::MeasuredBoards;
    }
    p.rooms[0].id = "room".into();
    let mut r = Run::new("Shared run", RunKind::Wall);
    r.id = "run".into();
    r.fitting_allowance = Length::ZERO;
    for (i, id) in ["a", "b", "c"].iter().enumerate() {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = (*id).into();
        c.offset = Length::whole(i as i64 * 36);
        r.cabinets.push(c);
    }
    p.rooms[0].runs = vec![r];
    p.cutting.trim = Length::ZERO;
    p.cutting.lumber_trim = Length::ZERO;
    for s in &mut p.stocks {
        s.price_cents = Some(10000);
    }
    p
}
fn part(id: &str, cab: &str, mat: &str, w: &str, h: &str) -> Part {
    Part {
        id: id.into(),
        cabinet_id: cab.into(),
        run_id: "run".into(),
        room_id: "room".into(),
        name: id.into(),
        role: "case-side".into(),
        material_id: mat.into(),
        width: l(w),
        length: l(h),
        thickness: l("3/4"),
        finished_width: l(w),
        finished_length: l(h),
        finished_thickness: None,
        quantity: 1,
        grain: Grain::AlongLength,
        allow_rotation: false,
        origin: [Length::ZERO; 3],
        axes: [Axis::X, Axis::Z],
        machining: vec![],
        ready: true,
        notes: vec![],
        assembly_step: 1,
        shared_with: vec![],
    }
}
fn cost(e: &estimate::Estimate, scope: &str, id: &str) -> i64 {
    let r = e
        .scopes
        .iter()
        .find(|s| s.scope == scope && s.id == id)
        .unwrap();
    assert_eq!(r.purchase_total_cents, Some(r.known_purchase_cents));
    r.known_purchase_cents
}
fn reconciles(e: &estimate::Estimate, expected: i64) {
    assert_eq!(e.purchase_total_cents, Some(expected));
    for level in ["cabinet", "run", "room", "project"] {
        assert_eq!(
            e.scopes
                .iter()
                .filter(|s| s.scope == level)
                .map(|s| s.known_purchase_cents)
                .sum::<i64>(),
            expected,
            "{level}"
        );
    }
}
#[test]
fn shared_purchase_membership_and_standalone_scope_preserve_physical_geometry() {
    let p = fixture();
    let mut shared = part("shared", "a", "ply34", "10", "10");
    shared.shared_with = vec!["a".into(), "b".into(), "b".into(), "absent".into()];
    let d = Design {
        parts: vec![shared, part("private", "c", "ply34", "10", "10")],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    assert!(cuts.exclusions.is_empty());
    assert_eq!(cuts.sheets.len(), 1);
    let e = estimate::estimate(&p, &d, &cuts);
    reconciles(&e, 10000);
    assert_eq!(cost(&e, "cabinet", "a"), 2500);
    assert_eq!(cost(&e, "cabinet", "b"), 2500);
    assert_eq!(cost(&e, "cabinet", "c"), 5000);
    assert!(!e.scopes.iter().any(|s| s.id == "absent"));
    let (sp, sd) = application::scoped_export(&p, &d, "cabinet", "b").unwrap();
    assert_eq!(sd.parts.len(), 1);
    assert_eq!(sd.parts[0].id, d.parts[0].id);
    assert_eq!(sd.parts[0].length, l("10"));
    assert_eq!(sd.parts[0].cabinet_id, "a");
    let e = estimate::estimate(&sp, &sd, &cutting::optimize(&sp, &sd));
    reconciles(&e, 10000);
    assert_eq!(cost(&e, "cabinet", "b"), 10000);
    assert!(!e.scopes.iter().any(|s| s.scope == "cabinet" && s.id != "b"));
}
#[test]
fn shared_hardwood_stock_and_extra_reserve_split_once() {
    let mut p = fixture();
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .purchase_allowance_percent = 100.;
    let s = p
        .stocks
        .iter_mut()
        .find(|s| s.material_id == "poplar")
        .unwrap();
    s.price_unit = PriceUnit::BoardFoot;
    s.price_cents = Some(100);
    let mut shared = part("rail", "a", "poplar", "6", "96");
    shared.shared_with = vec!["a".into(), "b".into()];
    let d = Design {
        parts: vec![shared],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    assert!(cuts.exclusions.is_empty());
    assert_eq!(cuts.boards.len(), 1);
    let e = estimate::estimate(&p, &d, &cuts);
    assert_eq!(
        e.lines
            .iter()
            .find(|l| l.kind == "estimated_allowance")
            .unwrap()
            .purchase_cost_cents,
        Some(400)
    );
    reconciles(&e, 800);
    assert_eq!(cost(&e, "cabinet", "a"), 400);
    assert_eq!(cost(&e, "cabinet", "b"), 400);
}
#[test]
fn monetary_overflow_is_incomplete_instead_of_a_zero_or_wrapped_total() {
    let mut p = fixture();
    let ids = [p.hardware[0].id.clone(), p.hardware[1].id.clone()];
    for h in &mut p.hardware[..2] {
        h.price_cents = Some(1i64 << 62);
        h.package_quantity = 1;
    }
    let d = Design {
        hardware: ids
            .iter()
            .map(|id| HardwareUse {
                hardware_id: id.clone(),
                cabinet_id: "a".into(),
                quantity: 1,
                purpose: "overflow".into(),
                ready: true,
            })
            .collect(),
        ..Default::default()
    };
    let e = estimate::estimate(&p, &d, &cutting::optimize(&p, &d));
    assert!(e.lines.iter().all(|l| l.purchase_cost_cents.is_some()));
    assert_eq!(e.purchase_total_cents, None);
    assert_eq!(e.consumed_total_cents, None);
    p.hardware[0].price_cents = Some(i64::MAX);
    let d = Design {
        hardware: vec![HardwareUse {
            hardware_id: ids[0].clone(),
            cabinet_id: "a".into(),
            quantity: 2,
            purpose: "overflow".into(),
            ready: true,
        }],
        ..Default::default()
    };
    let e = estimate::estimate(&p, &d, &cutting::optimize(&p, &d));
    assert_eq!(e.lines[0].purchase_cost_cents, None);
    assert_eq!(e.purchase_total_cents, None);
}
#[test]
fn back_groove_scribe_and_custom_slide_readiness_are_explicit() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.truncate(1);
    let c = &mut p.rooms[0].runs[0].cabinets[0];
    c.scribe_left = l("1/2");
    let mut profile = p.profiles[0].clone();
    profile.case_inset_left = l("1/4");
    c.profile_override = Some(profile);
    let d = engine::calculate(&p);
    let stile = d.parts.iter().find(|x| x.id == "a/frame-left").unwrap();
    assert_eq!(stile.width, l("2"));
    assert_eq!(stile.finished_width, l("1 1/2"));
    let side = d.parts.iter().find(|x| x.id == "a/case-left").unwrap();
    assert_eq!(side.origin[0], l("1/4"));
    let brace = d.parts.iter().find(|x| x.id == "a/brace-top-back").unwrap();
    let groove = brace
        .machining
        .iter()
        .find(|m| m.kind == "groove" && m.face == "underside")
        .unwrap();
    let back = d.parts.iter().find(|x| x.id == "a/case-back").unwrap();
    assert_eq!(
        back.origin[2] + back.finished_length,
        brace.origin[2] + groove.depth
    );
    let mut slide = p
        .hardware
        .iter()
        .find(|h| h.kind == HardwareKind::Slide)
        .unwrap()
        .clone();
    slide.id = "custom-slide".into();
    slide.sku = "CUSTOM".into();
    p.rooms[0].runs[0].cabinets[0].slide_id = slide.id.clone();
    p.hardware.push(slide);
    let d = engine::calculate(&p);
    assert!(d.issues.iter().any(|i| i.field == "drawer_machining"));
    assert!(
        d.parts
            .iter()
            .filter(|x| x.role == "drawer-side")
            .all(|p| !p.ready)
    );
    assert!(
        !d.parts
            .iter()
            .flat_map(|p| &p.machining)
            .any(|m| m.kind == "bore"
                && m.width == Length::mm(6, 1)
                && m.depth == Length::mm(10, 1))
    );
}

#[test]
fn excluded_shared_part_marks_only_its_contributing_scopes_incomplete() {
    let project = fixture();
    let mut shared = part("shared", "a", "ply34", "10", "10");
    shared.shared_with = vec!["b".into()];
    shared.ready = false;
    let design = Design {
        parts: vec![shared, part("private", "c", "ply34", "10", "10")],
        ..Default::default()
    };
    let cuts = cutting::optimize(&project, &design);
    let estimate = estimate::estimate(&project, &design, &cuts);
    assert_eq!(estimate.purchase_total_cents, None);
    for id in ["a", "b"] {
        let scope = estimate
            .scopes
            .iter()
            .find(|s| s.scope == "cabinet" && s.id == id)
            .unwrap();
        assert_eq!(scope.purchase_total_cents, None);
    }
    assert_eq!(cost(&estimate, "cabinet", "c"), 10000);
}
