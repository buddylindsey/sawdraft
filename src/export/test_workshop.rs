#[path = "../../tests/support/cut_accounting.rs"]
mod cut_accounting;
#[path = "../../tests/support/layout_variations.rs"]
mod layout_variations;
use sawdraft::{
    cutting::{self, CutAxis, Offcut},
    defaults, estimate,
    measure::Length,
};
fn part(id: &str, material: &str, w: &str, lng: &str, quantity: u32) -> Part {
    Part {
        id: id.into(),
        cabinet_id: "cab-a".into(),
        run_id: "run-a".into(),
        room_id: "room-a".into(),
        name: format!("Test {id}"),
        role: "panel".into(),
        material_id: material.into(),
        width: l(w),
        length: l(lng),
        thickness: l("3/4"),
        finished_width: l(w),
        finished_length: l(lng),
        finished_thickness: None,
        quantity,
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
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    for offer in p.hardwood_purchasing.values_mut() {
        offer.mode = HardwoodMode::MeasuredBoards;
    }
    p.id = "workshop-fixture".into();
    p.revision = 42;
    p.rooms[0].id = "room-a".into();
    let mut r = Run::new("Shared run", RunKind::Wall);
    r.id = "run-a".into();
    for id in ["cab-a", "cab-b"] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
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
fn same(a: &Offcut, b: &Offcut) -> bool {
    a.x == b.x && a.y == b.y && a.width == b.width && a.length == b.length
}
#[test]
fn every_cut_replays_as_full_guillotine_cut_with_exact_parts_and_kerf() {
    let mut p = fixture();
    p.cutting.trim = l("1/4");
    p.cutting.max_panel_width = l("24");
    p.cutting.max_panel_length = l("48");
    let d = Design {
        parts: vec![part("panel", "ply34", "10", "20", 7)],
        ..Default::default()
    };
    let plan = cutting::optimize(&p, &d);
    assert!(plan.exclusions.is_empty(), "{:?}", plan.exclusions);
    assert_eq!(plan.sheets.iter().flat_map(|s| &s.placements).count(), 7);
    replay(&p, &d, &plan);
}
fn replay(p: &Project, d: &Design, plan: &cutting::CutPlan) {
    cut_accounting::reconcile(p, d, plan).unwrap();
    for sheet in &plan.sheets {
        let mut leaves = vec![Offcut {
            x: Length::ZERO,
            y: Length::ZERO,
            width: sheet.width,
            length: sheet.length,
        }];
        for (i, c) in sheet.cuts.iter().enumerate() {
            assert_eq!(c.step, i as u32 + 1);
            assert_eq!(c.kerf, p.cutting.kerf);
            let index = leaves
                .iter()
                .position(|r| same(r, &c.panel))
                .expect("cut source must exist from earlier full cuts");
            let r = leaves.remove(index);
            let (a, b) = match c.axis {
                CutAxis::Rip => {
                    assert_eq!(c.start, r.y);
                    assert_eq!(c.end, r.y + r.length);
                    let left = c.position - r.x;
                    (
                        Offcut {
                            x: r.x,
                            y: r.y,
                            width: left,
                            length: r.length,
                        },
                        Offcut {
                            x: c.position + c.kerf,
                            y: r.y,
                            width: r.width - left - c.kerf,
                            length: r.length,
                        },
                    )
                }
                CutAxis::Crosscut => {
                    assert_eq!(c.start, r.x);
                    assert_eq!(c.end, r.x + r.width);
                    let low = c.position - r.y;
                    (
                        Offcut {
                            x: r.x,
                            y: r.y,
                            width: r.width,
                            length: low,
                        },
                        Offcut {
                            x: r.x,
                            y: c.position + c.kerf,
                            width: r.width,
                            length: r.length - low - c.kerf,
                        },
                    )
                }
            };
            if a.width > Length::ZERO && a.length > Length::ZERO {
                leaves.push(a);
            }
            if b.width > Length::ZERO && b.length > Length::ZERO {
                leaves.push(b);
            }
        }
        for placed in &sheet.placements {
            assert!(
                placed.width <= p.cutting.max_panel_width
                    && placed.length <= p.cutting.max_panel_length
            );
            assert!(placed.x >= p.cutting.trim && placed.y >= p.cutting.trim);
            assert!(placed.x + placed.width <= sheet.width - p.cutting.trim);
            let r = Offcut {
                x: placed.x,
                y: placed.y,
                width: placed.width,
                length: placed.length,
            };
            let i = leaves
                .iter()
                .position(|leaf| same(leaf, &r))
                .expect("every blank must be an executable cut leaf");
            leaves.remove(i);
        }
    }
}

#[test]
fn grain_and_rotation_control_geometric_fit() {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "ply34");
    p.stocks[0].width = l("20");
    p.stocks[0].length = l("40");
    let mut a = part("a", "ply34", "30", "10", 1);
    a.allow_rotation = true;
    let mut d = Design {
        parts: vec![a],
        ..Default::default()
    };
    assert_eq!(cutting::optimize(&p, &d).exclusions[0].quantity, 1);
    d.parts[0].grain = Grain::Any;
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert!(c.exclusions.is_empty());
    assert!(c.sheets[0].placements[0].rotated);
    d.parts[0].allow_rotation = false;
    assert_eq!(cutting::optimize(&p, &d).exclusions.len(), 1);
}
#[test]
fn offcuts_are_unique_and_stock_limits_are_enforced() {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "ply34");
    let mut off = p.stocks[0].clone();
    off.id = "one-physical-offcut".into();
    off.kind = StockKind::Offcut;
    off.existing = true;
    off.width = l("20");
    off.length = l("30");
    off.available = Some(9);
    p.stocks[0].available = Some(0);
    p.stocks.push(off);
    let d = Design {
        parts: vec![part("a", "ply34", "18", "28", 2)],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(c.sheets.len(), 1);
    assert!(c.sheets[0].existing);
    assert_eq!(c.exclusions[0].quantity, 1);
    p.cutting.use_offcuts = false;
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert!(c.sheets.is_empty());
    assert_eq!(c.exclusions[0].quantity, 2);
}
#[test]
fn thickness_groups_and_lumber_width_are_physical_constraints() {
    let mut p = fixture();
    p.stocks
        .retain(|s| s.material_id == "ply34" || s.material_id == "poplar");
    let mut d = Design {
        parts: vec![
            part("thin", "ply34", "10", "20", 1),
            part("wrong-thickness", "ply34", "10", "20", 1),
            part("too-wide", "poplar", "8", "20", 1),
            part("too-thick", "poplar", "2", "20", 1),
            part("ready-lumber", "poplar", "2", "20", 2),
        ],
        ..Default::default()
    };
    d.parts[1].thickness = l("1/2");
    d.parts[3].thickness = l("5/4");
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(c.sheets.iter().flat_map(|s| &s.placements).count(), 1);
    assert_eq!(c.boards.iter().flat_map(|s| &s.placements).count(), 2);
    for id in ["wrong-thickness", "too-wide", "too-thick"] {
        assert!(c.exclusions.iter().any(|e| e.part_id == id));
    }
}
#[test]
fn readiness_and_panel_limits_exclude_explicitly() {
    let mut p = fixture();
    p.cutting.max_panel_width = l("12");
    let mut a = part("provisional", "ply34", "10", "10", 2);
    a.ready = false;
    let d = Design {
        parts: vec![a, part("oversize", "ply34", "20", "20", 1)],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert!(c.sheets.is_empty());
    assert_eq!(c.exclusions.len(), 2);
    let e = estimate::estimate(&p, &d, &c);
    assert!(e.purchase_total_cents.is_none());
    assert!(!e.issues.is_empty());
}
#[test]
fn shared_sheet_and_hardware_packages_round_once_and_allocations_reconcile() {
    let mut p = fixture();
    let hardware = p.hardware.iter_mut().find(|h| h.id == "shelf-pin").unwrap();
    hardware.price_cents = Some(100);
    hardware.package_quantity = 4;
    hardware.price_unit = PriceUnit::Package;
    let mut b = part("b", "ply34", "10", "10", 1);
    b.cabinet_id = "cab-b".into();
    let d = Design {
        parts: vec![part("a", "ply34", "10", "10", 1), b],
        hardware: vec![
            HardwareUse {
                hardware_id: "shelf-pin".into(),
                cabinet_id: "cab-a".into(),
                quantity: 3,
                purpose: "pins".into(),
                ready: true,
            },
            HardwareUse {
                hardware_id: "shelf-pin".into(),
                cabinet_id: "cab-b".into(),
                quantity: 3,
                purpose: "pins".into(),
                ready: true,
            },
        ],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(c.sheets.len(), 1);
    let e = estimate::estimate(&p, &d, &c);
    assert_eq!(e.purchase_total_cents, Some(10200));
    let pins = e.lines.iter().find(|l| l.id == "shelf-pin").unwrap();
    assert_eq!(pins.purchase_quantity, 2);
    assert_eq!(pins.leftover, 2.);
    for scope in ["cabinet", "run", "room"] {
        assert_eq!(
            e.scopes
                .iter()
                .filter(|s| s.scope == scope)
                .map(|s| s.known_purchase_cents)
                .sum::<i64>(),
            10200
        );
    }
}
#[test]
fn slide_pair_is_one_logical_usage_and_accessories_are_not_expanded_twice() {
    let mut p = fixture();
    let h = &mut p.hardware[0];
    h.price_cents = Some(2700);
    let d = Design {
        hardware: vec![HardwareUse {
            hardware_id: h.id.clone(),
            cabinet_id: "cab-a".into(),
            quantity: 3,
            purpose: "three drawer pairs".into(),
            ready: true,
        }],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    let e = estimate::estimate(&p, &d, &c);
    assert_eq!(e.lines.len(), 1);
    assert_eq!(e.lines[0].purchase_quantity, 3);
    assert_eq!(e.purchase_total_cents, Some(8100));
}
#[test]
fn missing_price_is_unknown_but_explicit_zero_is_known_and_existing_cash_is_separate() {
    let mut p = fixture();
    let d = Design {
        parts: vec![part("a", "ply34", "10", "10", 1)],
        ..Default::default()
    };
    let stock = p
        .stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34")
        .unwrap();
    stock.price_cents = None;
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    let e = estimate::estimate(&p, &d, &c);
    assert!(e.purchase_total_cents.is_none());
    assert!(!e.missing_prices.is_empty());
    p.stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34")
        .unwrap()
        .price_cents = Some(0);
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(estimate::estimate(&p, &d, &c).purchase_total_cents, Some(0));
    let s = p
        .stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34")
        .unwrap();
    s.existing = true;
    s.price_cents = None;
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    let e = estimate::estimate(&p, &d, &c);
    assert_eq!(e.purchase_total_cents, Some(0));
    assert_eq!(e.consumed_total_cents, None);
    assert_eq!(e.lines[0].existing_quantity, 1);
}
#[test]
fn hardwood_finished_rough_selected_and_allowance_are_distinct() {
    let mut p = fixture();
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .purchase_allowance_percent = 20.;
    let d = Design {
        parts: vec![part("rail", "poplar", "2", "24", 2)],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(c.boards.len(), 1);
    let e = estimate::estimate(&p, &d, &c);
    let m = &e.materials[0];
    assert!((m.finished_board_feet - 0.5).abs() < 1e-9);
    assert!((m.rough_required_board_feet - 2. / 3.).abs() < 1e-9);
    assert!((m.selected_stock_board_feet - 4.).abs() < 1e-9);
    assert!((m.estimated_purchase_board_feet - 4.).abs() < 1e-9);
    assert!(
        !e.lines.iter().any(|l| l.kind == "estimated_allowance"),
        "layout waste must not be multiplied again"
    );
}
#[test]
fn reports_preserve_revision_identifiers_status_and_csv_escaping() {
    let mut p = fixture();
    p.rooms.clear();
    let mut a = part("panel-a", "ply34", "10", "10", 1);
    a.name = "Panel, \"A\"\nsecond line".into();
    let mut b = part("panel-b", "ply34", "10", "10", 1);
    b.ready = false;
    let d = Design {
        parts: vec![a, b],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    let e = estimate::estimate(&p, &d, &c);
    let dir =
        std::env::temp_dir().join(format!("cabinet-workshop-report-{}", uuid::Uuid::new_v4()));
    let files = super::export_synthetic_all(&p, &d, &c, &e, &dir, false).unwrap();
    assert!(files.iter().all(|path| path.is_file()));
    for name in [
        "parts-all.csv",
        "parts-ready.csv",
        "aliases.csv",
        "procurement-summary.csv",
        "purchases.csv",
    ] {
        assert!(
            files
                .iter()
                .any(|path| path.file_name().is_some_and(|file| file == name)),
            "Missing {name}"
        );
    }
    let all = std::fs::read_to_string(dir.join("parts-all.csv")).unwrap();
    assert!(all.contains("\"Panel, \"\"A\"\"\nsecond line\""));
    assert!(all.contains("workshop-fixture,42,panel-b"));
    assert!(all.contains("provisional"));
    let ready = std::fs::read_to_string(dir.join("parts-ready.csv")).unwrap();
    assert!(ready.contains("panel-a"));
    assert!(!ready.contains("panel-b"));
    let pdf = std::fs::read(dir.join("workshop-revision-42.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let source = String::from_utf8(pdf).unwrap();
    assert!(source.contains("revision 42"));
    assert!(source.contains("X00-P01"));
    assert!(
        std::fs::read_to_string(dir.join("aliases.csv"))
            .unwrap()
            .contains("panel-a")
    );
    assert!(source.contains("Cost incomplete"));
    assert!(source.contains("1 held"));
    let source = ReportSource::synthetic_for_export_tests(
        p.clone(),
        d.clone(),
        p.clone(),
        d.clone(),
        c.clone(),
        e.clone(),
        ReportScopeSelection {
            kind: "project".into(),
            id: p.id.clone(),
            name: p.name.clone(),
        },
        PurchaseBasis::WholeProject,
    );
    assert_eq!(source.key().project_id, p.id);
    assert_eq!(source.key().revision, p.revision);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tiny_shared_purchase_never_creates_negative_scope_costs() {
    let mut p = fixture();
    for i in 2..7 {
        let mut c = Cabinet::preset(CabinetKind::Base, "tiny share");
        c.id = format!("cab-{i}");
        p.rooms[0].runs[0].cabinets.push(c);
    }
    let h = p.hardware.iter_mut().find(|h| h.id == "shelf-pin").unwrap();
    h.package_quantity = 10;
    h.price_cents = Some(4);
    let uses = p.rooms[0].runs[0]
        .cabinets
        .iter()
        .map(|c| HardwareUse {
            hardware_id: "shelf-pin".into(),
            cabinet_id: c.id.clone(),
            quantity: 1,
            purpose: "one pin".into(),
            ready: true,
        })
        .collect();
    let d = Design {
        hardware: uses,
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    let e = estimate::estimate(&p, &d, &c);
    assert_eq!(e.purchase_total_cents, Some(4));
    let costs: Vec<_> = e.scopes.iter().filter(|s| s.scope == "cabinet").collect();
    assert_eq!(costs.len(), 7);
    assert!(costs.iter().all(|s| s.known_purchase_cents >= 0));
    assert_eq!(costs.iter().map(|s| s.known_purchase_cents).sum::<i64>(), 4);
}

#[test]
fn finite_stock_must_supply_the_whole_priced_package() {
    let mut p = fixture();
    let s = p
        .stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34")
        .unwrap();
    s.package_quantity = 4;
    s.available = Some(1);
    let d = Design {
        parts: vec![part("one", "ply34", "10", "10", 1)],
        ..Default::default()
    };
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert_eq!(c.exclusions.len(), 1);
    assert!(c.sheets.is_empty());
    p.stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34")
        .unwrap()
        .available = Some(4);
    let c = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &c).unwrap();
    assert!(c.exclusions.is_empty());
    let e = estimate::estimate(&p, &d, &c);
    assert_eq!(e.lines[0].purchase_quantity, 1);
    assert_eq!(e.purchase_total_cents, Some(10000));
}

fn split_fixture() -> (Project, Design) {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "ply34");
    p.stocks[0].width = l("10");
    p.stocks[0].length = l("10");
    p.cutting.kerf = l("1/8");
    p.cutting.max_panel_width = l("10");
    p.cutting.max_panel_length = l("10");
    let d = Design {
        parts: vec![
            part("A", "ply34", "4", "7 1/2", 1),
            part("B", "ply34", "7", "2", 1),
            part("C", "ply34", "3", "4", 1),
        ],
        ..Default::default()
    };
    (p, d)
}
#[test]
fn portfolio_preserves_full_width_remainder_and_uses_one_sheet_deterministically() {
    let (p, d) = split_fixture();
    // Original longest-first/rip-first puts A on sheet 1, leaving only
    // 5 7/8 x 10 and 4 x 2 3/8 rectangles. Neither can contain B (7 x 2),
    // so that pass opens sheet 2. Crosscut-first preserves a 10 x 2 3/8 top.
    let plan = cutting::optimize(&p, &d);
    assert!(plan.exclusions.is_empty());
    assert_eq!(plan.sheets.len(), 1);
    let sheet = &plan.sheets[0];
    assert_eq!(sheet.placements.len(), 3);
    assert_eq!(sheet.cuts.len(), 6);
    assert_eq!(sheet.cuts[0].axis, CutAxis::Crosscut);
    assert_eq!(sheet.cuts[0].position, l("7 1/2"));
    let a = sheet.placements.iter().find(|a| a.part_id == "A").unwrap();
    let b = sheet.placements.iter().find(|a| a.part_id == "B").unwrap();
    let c = sheet.placements.iter().find(|a| a.part_id == "C").unwrap();
    assert_eq!((a.x, a.y), (l("0"), l("0")));
    assert_eq!((b.x, b.y), (l("0"), l("7 5/8")));
    assert_eq!((c.x, c.y), (l("4 1/8"), l("0")));
    assert!(sheet.placements.iter().all(|a| !a.rotated));
    replay(&p, &d, &plan);
    let again = cutting::optimize(&p, &d);
    assert_eq!(
        serde_json::to_value(&plan).unwrap(),
        serde_json::to_value(&again).unwrap()
    );
}
#[test]
fn portfolio_respects_finite_packaged_stock_and_reconciles_package_cash() {
    let (mut p, d) = split_fixture();
    p.cutting.prefer_low_cost = true;
    p.stocks[0].package_quantity = 4;
    p.stocks[0].price_unit = PriceUnit::Package;
    p.stocks[0].price_cents = Some(900);
    p.stocks[0].available = Some(4);
    let plan = cutting::optimize(&p, &d);
    assert_eq!(plan.sheets.len(), 1);
    assert!(plan.exclusions.is_empty());
    replay(&p, &d, &plan);
    let estimate = estimate::estimate(&p, &d, &plan);
    let line = estimate
        .lines
        .iter()
        .find(|a| a.id == p.stocks[0].id)
        .unwrap();
    assert_eq!(line.required, 1.);
    assert_eq!(line.purchase_quantity, 1);
    assert_eq!(line.billed_quantity, 1.);
    assert_eq!(estimate.purchase_total_cents, Some(900));
    p.stocks[0].available = Some(1);
    let unavailable = cutting::optimize(&p, &d);
    assert!(unavailable.sheets.is_empty());
    assert_eq!(
        unavailable
            .exclusions
            .iter()
            .map(|e| e.quantity)
            .sum::<u32>(),
        3
    );
}

#[test]
fn portfolio_improves_coverage_when_only_one_physical_sheet_is_available() {
    let (mut p, d) = split_fixture();
    p.stocks[0].available = Some(1);
    let plan = cutting::optimize(&p, &d);
    assert!(plan.exclusions.is_empty());
    assert_eq!(plan.sheets.len(), 1);
    assert_eq!(plan.sheets[0].placements.len(), 3);
    replay(&p, &d, &plan);
}

#[test]
fn low_cost_portfolio_compares_whole_packages_and_never_treats_unknown_as_free() {
    let (mut p, _) = split_fixture();
    p.cutting.prefer_low_cost = true;
    p.stocks[0].price_unit = PriceUnit::Package;
    p.stocks[0].package_quantity = 4;
    p.stocks[0].price_cents = Some(10000);
    let mut single = p.stocks[0].clone();
    single.id = "single-sheet".into();
    single.package_quantity = 1;
    single.price_unit = PriceUnit::Each;
    single.price_cents = Some(4000);
    p.stocks.push(single);
    let d = Design {
        parts: vec![part("small", "ply34", "2", "2", 1)],
        ..Default::default()
    };
    // Historical per-piece prices favor the $100 four-pack ($25/piece).
    // Buying one $40 sheet has lower actual cash outlay.
    let plan = cutting::optimize(&p, &d);
    assert_eq!(plan.sheets[0].stock_id, "single-sheet");
    assert_eq!(
        estimate::estimate(&p, &d, &plan).purchase_total_cents,
        Some(4000)
    );
    p.stocks[1].price_cents = None;
    let unknown = cutting::optimize(&p, &d);
    assert_eq!(unknown.sheets[0].stock_id, p.stocks[0].id);
    assert_eq!(
        estimate::estimate(&p, &d, &unknown).purchase_total_cents,
        Some(10000)
    );
    p.stocks[1].price_cents = Some(0);
    let free = cutting::optimize(&p, &d);
    assert_eq!(free.sheets[0].stock_id, "single-sheet");
    assert_eq!(
        estimate::estimate(&p, &d, &free).purchase_total_cents,
        Some(0)
    );
    replay(&p, &d, &free);
}

#[test]
fn portfolio_can_open_a_larger_sheet_when_it_reduces_total_purchases() {
    let (mut p, _) = split_fixture();
    p.stocks[0].width = l("6");
    p.stocks[0].price_cents = Some(1000);
    let mut large = p.stocks[0].clone();
    large.id = "large-sheet".into();
    large.width = l("10");
    large.price_cents = Some(1500);
    p.stocks.push(large);
    let d = Design {
        parts: vec![part("panels", "ply34", "4", "8", 2)],
        ..Default::default()
    };
    // Two 6x10 sheets consume 120 square inches and cost $20.
    // One 10x10 sheet holds both panels, consumes 100 and costs $15.
    for prefer_low_cost in [false, true] {
        p.cutting.prefer_low_cost = prefer_low_cost;
        let plan = cutting::optimize(&p, &d);
        assert!(plan.exclusions.is_empty());
        assert_eq!(plan.sheets.len(), 1);
        assert_eq!(plan.sheets[0].stock_id, "large-sheet");
        assert_eq!(
            estimate::estimate(&p, &d, &plan).purchase_total_cents,
            Some(1500)
        );
        replay(&p, &d, &plan);
    }
}

#[test]
fn demand_oracle_rejects_wrong_sizes_missing_units_and_duplicate_instances() {
    let p = fixture();
    let d = Design {
        parts: vec![part("panel", "ply34", "10", "20", 7)],
        ..Default::default()
    };
    let plan = cutting::optimize(&p, &d);
    cut_accounting::reconcile(&p, &d, &plan).unwrap();
    for mutation in 0..7 {
        let mut bad = plan.clone();
        match mutation {
            0 => bad.sheets[0].placements[0].width = l("9"),
            1 => bad.sheets[0].placements[1].instance = bad.sheets[0].placements[0].instance,
            2 => {
                bad.sheets[0].placements.pop();
            }
            3 => bad.sheets[0].placements[0].part_id = "invented-part".into(),
            4 => bad.sheets[0].material_id = "poplar".into(),
            5 => bad.sheets[0].placements[0].rotated = true,
            _ => bad.exclusions.push(cutting::Exclusion {
                part_id: "panel".into(),
                quantity: 1,
                reason: "extra unit".into(),
            }),
        }
        assert!(
            cut_accounting::reconcile(&p, &d, &bad).is_err(),
            "mutation {mutation} escaped"
        );
    }
    // A geometrically executable plan for the wrong blanks used to pass replay.
    let smaller = Design {
        parts: vec![part("panel", "ply34", "9", "19", 7)],
        ..Default::default()
    };
    let wrong = cutting::optimize(&p, &smaller);
    replay(&p, &smaller, &wrong);
    assert!(cut_accounting::reconcile(&p, &d, &wrong).is_err());
}

#[test]
fn mapped_bulk_and_excluded_quantities_reconcile_against_source_demand() {
    let mut p = fixture();
    p.hardwood_purchasing.get_mut("poplar").unwrap().mode = HardwoodMode::BulkBoardFeet;
    p.stocks.retain(|s| s.material_id != "poplar");
    let mut provisional = part("unverified", "ply34", "10", "20", 2);
    provisional.ready = false;
    let d = Design {
        parts: vec![
            part("panel", "ply34", "10", "20", 7),
            part("rails", "poplar", "2 1/4", "30", 6),
            part("oversize", "ply34", "200", "200", 3),
            provisional,
        ],
        ..Default::default()
    };
    let plan = cutting::optimize(&p, &d);
    assert_eq!(plan.sheets.iter().flat_map(|s| &s.placements).count(), 7);
    assert_eq!(
        plan.schedule_only.iter().map(|s| s.quantity).sum::<u32>(),
        6
    );
    assert_eq!(plan.exclusions.iter().map(|s| s.quantity).sum::<u32>(), 5);
    replay(&p, &d, &plan);
    let mut overcount = plan.clone();
    overcount.schedule_only[0].quantity += 1;
    assert!(cut_accounting::reconcile(&p, &d, &overcount).is_err());
    let mut missing = plan.clone();
    missing.exclusions.pop();
    assert!(cut_accounting::reconcile(&p, &d, &missing).is_err());
    p.hardwood_purchasing.get_mut("poplar").unwrap().mode = HardwoodMode::MeasuredBoards;
    assert!(cut_accounting::reconcile(&p, &d, &plan).is_err());
}

#[test]
fn complete_layouts_and_export_scopes_account_for_every_source_part() {
    use sawdraft::application::{Session, scoped_export};
    for name in layout_variations::NAMES {
        let session = Session::new(layout_variations::fixture(name));
        let p = session.project();
        let d = session.design();
        let mut scopes = vec![("project", p.id.as_str())];
        for room in &p.rooms {
            scopes.push(("room", &room.id));
            for run in &room.runs {
                scopes.push(("run", &run.id));
                for cabinet in &run.cabinets {
                    scopes.push(("cabinet", &cabinet.id));
                }
            }
        }
        for (scope, id) in scopes {
            let (p, d) = scoped_export(p, d, scope, id).unwrap();
            let plan = cutting::optimize(&p, &d);
            cut_accounting::reconcile(&p, &d, &plan)
                .unwrap_or_else(|e| panic!("{name} / {scope}: {e}"));
        }
    }
}
