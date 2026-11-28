use sawdraft::{
    cutting, defaults, estimate, measure::Length, model::*, persistence, purchasing, workshop,
};
fn l(v: &str) -> Length {
    v.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.cutting.trim = Length::ZERO;
    p.cutting.lumber_trim = Length::ZERO;
    let m = p.materials.iter_mut().find(|m| m.id == "poplar").unwrap();
    m.rough_thickness = l("1");
    m.purchase_allowance_percent = 20.;
    p.hardwood_purchasing
        .get_mut("poplar")
        .unwrap()
        .price_per_board_foot_cents = Some(800);
    p.stocks.retain(|s| s.material_id != "poplar");
    p
}
fn blank() -> Part {
    Part {
        id: "rail".into(),
        cabinet_id: String::new(),
        run_id: String::new(),
        room_id: String::new(),
        name: "Rail".into(),
        role: "rail".into(),
        material_id: "poplar".into(),
        width: l("1 1/2"),
        length: l("30"),
        thickness: l("3/4"),
        finished_width: l("1 1/4"),
        finished_length: l("29"),
        finished_thickness: None,
        quantity: 10,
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
fn demand(p: &Project, parts: Vec<Part>) -> (Design, cutting::CutPlan, estimate::Estimate) {
    let d = Design {
        parts,
        ..Default::default()
    };
    let c = cutting::optimize(p, &d);
    let e = estimate::estimate(p, &d, &c);
    (d, c, e)
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}
#[test]
fn worked_bulk_example_has_complete_schedule_without_invented_boards() {
    let p = fixture();
    let (d, c, e) = demand(&p, vec![blank()]);
    assert!(c.exclusions.is_empty());
    assert!(c.boards.is_empty());
    assert_eq!(c.schedule_only[0].quantity, 10);
    assert_eq!(e.purchase_total_cents, Some(3000));
    let line = e.lines.iter().find(|l| l.kind == "bulk_hardwood").unwrap();
    near(line.required, 3.75);
    near(line.billed_quantity, 3.75);
    assert_eq!(line.purchase_quantity, 0);
    let m = &e.materials[0];
    near(m.rough_required_board_feet, 3.125);
    near(m.finished_board_feet, 1.8880208333333333);
    near(m.estimated_purchase_board_feet, 3.75);
    assert_eq!(m.minimum_blank_width, l("1 1/2"));
    assert_eq!(m.minimum_blank_length, l("30"));
    let w = workshop::summarize(&p, &d, &c, &e);
    assert_eq!(w.scheduled_blanks, 10);
    assert_eq!(w.schedule_only_blanks, 10);
    assert_eq!(w.allocated_blanks, 0);
    assert_eq!(w.unallocated_blanks, 0);
    assert!(w.blank_groups[0].batches[0].members[0].plan_ids.is_empty());
    assert_eq!(w.blank_groups[0].batches[0].quantity, 10);
    near(w.new_hardwood_board_feet, 3.75);
    near(w.reserve_board_feet, 0.);
    assert!(workshop::buy_label(&p, line).contains("3.75 board ft"));
}
#[test]
fn selected_owned_board_is_credited_once_and_remaining_blanks_stay_scheduled() {
    let mut p = fixture();
    p.stocks.push(Stock {
        id: "owned".into(),
        name: "Measured owned rail blank".into(),
        material_id: "poplar".into(),
        kind: StockKind::Board,
        width: l("1 1/2"),
        length: l("30"),
        existing: true,
        available: Some(1),
        price_cents: Some(800),
        price_unit: PriceUnit::BoardFoot,
        package_quantity: 1,
        supplier: String::new(),
        source: String::new(),
    });
    let (d, c, e) = demand(&p, vec![blank()]);
    assert_eq!(c.boards.len(), 1);
    assert!(c.boards[0].existing);
    assert_eq!(c.schedule_only[0].quantity, 9);
    let bulk = e.lines.iter().find(|l| l.kind == "bulk_hardwood").unwrap();
    near(bulk.required, 3.75);
    near(bulk.billed_quantity, 3.4375);
    assert_eq!(bulk.purchase_cost_cents, Some(2750));
    assert_eq!(e.purchase_total_cents, Some(2750));
    assert_eq!(e.consumed_total_cents, Some(2500));
    near(e.materials[0].selected_stock_board_feet, 0.3125);
    let w = workshop::summarize(&p, &d, &c, &e);
    assert_eq!(w.scheduled_blanks, 10);
    assert_eq!(w.allocated_blanks, 1);
    assert_eq!(w.schedule_only_blanks, 9);
    assert_eq!(w.total_new_boards, 0);
    assert_eq!(w.unallocated_blanks, 0);
}
#[test]
fn prices_zero_missing_and_overflow_are_distinct() {
    let mut p = fixture();
    for (price, expected) in [(None, None), (Some(0), Some(0)), (Some(i64::MAX), None)] {
        p.hardwood_purchasing
            .get_mut("poplar")
            .unwrap()
            .price_per_board_foot_cents = price;
        let (_, _, e) = demand(&p, vec![blank()]);
        assert_eq!(e.purchase_total_cents, expected);
        assert_eq!(e.lines[0].unit_price_cents, price);
    }
}
#[test]
fn provisional_and_incompatible_thickness_remain_explained_incomplete_demand() {
    let p = fixture();
    let mut provisional = blank();
    provisional.id = "provisional".into();
    provisional.ready = false;
    let mut thick = blank();
    thick.id = "thick".into();
    thick.thickness = l("5/4");
    let (d, c, e) = demand(&p, vec![blank(), provisional, thick]);
    assert_eq!(c.exclusions.len(), 2);
    assert_eq!(e.purchase_total_cents, None);
    near(e.materials[0].rough_required_board_feet, 3.125);
    let w = workshop::summarize(&p, &d, &c, &e);
    assert_eq!(w.scheduled_blanks, 10);
    assert_eq!(w.unallocated_blanks, 20);
}
#[test]
fn mixed_sheet_layout_and_bulk_no_geometry_have_separate_outputs() {
    let mut p = fixture();
    for stock in &mut p.stocks {
        stock.price_cents = Some(1000);
    }
    let mut sheet = blank();
    sheet.id = "side".into();
    sheet.material_id = "ply34".into();
    sheet.quantity = 1;
    sheet.width = l("10");
    sheet.length = l("20");
    let (d, c, e) = demand(&p, vec![blank(), sheet]);
    assert_eq!(c.sheets.len(), 1);
    assert_eq!(c.sheets[0].placements.len(), 1);
    assert!(c.boards.is_empty());
    assert_eq!(e.purchase_total_cents, Some(4000));
    let w = workshop::summarize(&p, &d, &c, &e);
    assert_eq!(w.scheduled_blanks, 11);
    assert_eq!(w.allocated_blanks, 1);
}
#[test]
fn settings_round_trip_and_quantity_thickness_allowance_changes_recalculate() {
    let mut p = fixture();
    let path = std::env::temp_dir().join(format!("bulk-hardwood-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(&p, &path).unwrap();
    p = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut b = blank();
    b.quantity = 20;
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .rough_thickness = l("5/4");
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .purchase_allowance_percent = 0.;
    p.hardwood_purchasing
        .get_mut("poplar")
        .unwrap()
        .price_per_board_foot_cents = Some(1000);
    let (_, _, e) = demand(&p, vec![b]);
    near(e.materials[0].rough_required_board_feet, 7.8125);
    assert_eq!(e.purchase_total_cents, Some(7813));
    let (_, c, e) = demand(&p, vec![]);
    assert!(c.schedule_only.is_empty());
    assert!(e.lines.is_empty());
    assert_eq!(e.purchase_total_cents, Some(0));
}
#[test]
fn bulk_scope_shares_reconcile_and_independent_purchase_recalculates() {
    let mut p = fixture();
    let mut run = Run::new("Shared run", RunKind::Wall);
    run.id = "run".into();
    for id in ["a", "b"] {
        let mut cab = Cabinet::preset(CabinetKind::Base, id);
        cab.id = id.into();
        run.cabinets.push(cab);
    }
    p.rooms[0].runs = vec![run];
    let mut a = blank();
    a.cabinet_id = "a".into();
    a.run_id = "run".into();
    a.room_id = p.rooms[0].id.clone();
    a.quantity = 3;
    let mut b = a.clone();
    b.id = "b-rail".into();
    b.cabinet_id = "b".into();
    b.quantity = 7;
    let (d, c, e) = demand(&p, vec![a, b]);
    assert_eq!(
        purchasing::allocated_cost(&p, &e, "cabinet", "a").unwrap(),
        Some(900)
    );
    assert_eq!(
        purchasing::allocated_cost(&p, &e, "cabinet", "b").unwrap(),
        Some(2100)
    );
    assert_eq!(purchasing::contributors(&p, &d, &c, &e.lines[0]).len(), 2);
    let (sp, sd) = sawdraft::application::scoped_export(&p, &d, "cabinet", "a").unwrap();
    let se = estimate::estimate(&sp, &sd, &cutting::optimize(&sp, &sd));
    assert_eq!(se.purchase_total_cents, Some(900));
    near(se.lines[0].required, 1.125);
}
#[test]
fn grain_finished_sizes_and_machining_keep_distinct_schedule_batches() {
    let p = fixture();
    let a = blank();
    let mut b = a.clone();
    b.id = "different-grain".into();
    b.grain = Grain::Any;
    b.allow_rotation = true;
    let mut c = a.clone();
    c.id = "different-finished".into();
    c.finished_length = l("28");
    let mut m = a.clone();
    m.id = "different-machining".into();
    m.machining.push(Machining {
        kind: "groove".into(),
        face: "inside".into(),
        x: l("0"),
        y: l("0"),
        width: l("1/4"),
        length: l("30"),
        depth: l("1/4"),
        note: String::new(),
    });
    let (d, c, e) = demand(&p, vec![a, b, c, m]);
    let w = workshop::summarize(&p, &d, &c, &e);
    assert_eq!(w.blank_groups[0].batches.len(), 4);
    assert_eq!(w.scheduled_blanks, 40);
}
#[test]
fn species_and_purchase_thickness_have_independent_targets_and_prices() {
    let mut p = fixture();
    let mut oak = p.material("poplar").unwrap().clone();
    oak.id = "oak".into();
    oak.name = "Oak".into();
    oak.rough_thickness = l("5/4");
    oak.purchase_allowance_percent = 0.;
    p.materials.push(oak);
    p.hardwood_purchasing.insert(
        "oak".into(),
        HardwoodPurchasing {
            mode: HardwoodMode::BulkBoardFeet,
            price_per_board_foot_cents: Some(1000),
            supplier: "Yard".into(),
            source: "Quote".into(),
        },
    );
    let mut wide = blank();
    wide.id = "wide".into();
    wide.material_id = "oak".into();
    wide.quantity = 2;
    wide.width = l("12");
    wide.length = l("24");
    let (_, c, e) = demand(&p, vec![blank(), wide]);
    assert!(c.boards.is_empty());
    assert_eq!(e.purchase_total_cents, Some(8000));
    let oak = e.materials.iter().find(|m| m.material_id == "oak").unwrap();
    near(oak.rough_required_board_feet, 5.);
    near(oak.estimated_purchase_board_feet, 5.);
    assert_eq!(oak.minimum_blank_width, l("12"));
}
#[test]
fn bulk_ignores_supplier_board_shapes_and_rejects_invalid_thickness_and_allowance() {
    let mut p = fixture();
    p.stocks.push(Stock {
        id: "catalog-board".into(),
        name: "Catalog board".into(),
        material_id: "poplar".into(),
        kind: StockKind::Board,
        width: l("12"),
        length: l("120"),
        existing: false,
        available: None,
        price_cents: Some(1),
        price_unit: PriceUnit::BoardFoot,
        package_quantity: 1,
        supplier: String::new(),
        source: String::new(),
    });
    let (_, c, e) = demand(&p, vec![blank()]);
    assert!(c.boards.is_empty());
    assert_eq!(e.purchase_total_cents, Some(3000));
    for (thickness, allowance) in [("0", 20.), ("1/2", 20.), ("1", -1.)] {
        let m = p.materials.iter_mut().find(|m| m.id == "poplar").unwrap();
        m.rough_thickness = l(thickness);
        m.purchase_allowance_percent = allowance;
        let (_, c, e) = demand(&p, vec![blank()]);
        assert_eq!(c.exclusions.len(), 1);
        assert!(c.schedule_only.is_empty());
        assert_eq!(e.purchase_total_cents, None);
    }
}
#[test]
fn new_v3_hardwood_without_an_offer_defaults_to_bulk_without_shapes() {
    let mut p = fixture();
    let mut material = p.material("poplar").unwrap().clone();
    material.id = "maple".into();
    material.name = "Maple".into();
    p.materials.push(material);
    let mut part = blank();
    part.material_id = "maple".into();
    assert!(p.bulk_hardwood("maple").is_some());
    assert!(p.bulk_hardwood("ply34").is_none());
    assert!(p.bulk_hardwood("missing").is_none());
    let (_, cuts, estimate) = demand(&p, vec![part]);
    assert!(cuts.exclusions.is_empty());
    assert_eq!(cuts.schedule_only[0].quantity, 10);
    assert_eq!(
        estimate
            .lines
            .iter()
            .find(|l| l.id == "bulk-maple")
            .unwrap()
            .required,
        3.75
    );
    assert!(estimate.purchase_total_cents.is_none());
    let loaded = persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap();
    assert!(loaded.bulk_hardwood("maple").is_some());
    p.hardwood_purchasing.insert(
        "maple".into(),
        HardwoodPurchasing {
            mode: HardwoodMode::MeasuredBoards,
            ..Default::default()
        },
    );
    assert!(p.bulk_hardwood("maple").is_none());
    p.hardwood_purchasing.remove("maple");
    p.format_version = 2;
    assert!(p.bulk_hardwood("maple").is_none());
}
