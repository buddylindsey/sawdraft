#[path = "../support/mod.rs"]
mod support;
use crate::{
    application::{Session, part_fingerprint},
    cutting, defaults, estimate,
    measure::Length,
    model::*,
    persistence,
    project_work::{self, ProductionState},
};
fn l(v: &str) -> Length {
    v.parse().unwrap()
}
fn fixture() -> Session {
    let mut p = defaults::legacy_project();
    p.cutting.trim = Length::ZERO;
    p.cutting.lumber_trim = Length::ZERO;
    let mut run = Run::new("Test", RunKind::Wall);
    run.id = "run".into();
    let mut cab = Cabinet::preset(CabinetKind::Base, "Cabinet");
    cab.id = "cab".into();
    run.cabinets.push(cab);
    p.rooms[0].runs = vec![run];
    for stock in &mut p.stocks {
        stock.price_cents = Some(1000);
    }
    Session::new(p)
}
fn part(s: &Session, id: &str, material: &str, width: &str, length: &str, quantity: u32) -> Part {
    Part {
        id: id.into(),
        cabinet_id: "cab".into(),
        run_id: "run".into(),
        room_id: s.project.rooms[0].id.clone(),
        name: id.into(),
        role: "test".into(),
        material_id: material.into(),
        width: l(width),
        length: l(length),
        thickness: l("3/4"),
        finished_width: l(width),
        finished_length: l(length),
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
fn summary(s: &Session) -> project_work::ProcurementSummary {
    let cuts = cutting::optimize(&s.project, &s.design);
    let e = estimate::estimate(&s.project, &s.design, &cuts);
    project_work::procurement(&s.project, &s.design, &cuts, &e, &s.project.id)
}
fn record(s: &Session, basis: SupplyBasis, a: f64, o: f64, r: f64) -> MaterialRecord {
    MaterialRecord {
        id: "confirmation".into(),
        scope_id: s.project.id.clone(),
        basis,
        available_quantity: a,
        ordered_quantity: o,
        received_quantity: r,
        source: "Counted in shop / supplier order".into(),
        recorded_revision: s.project.revision,
    }
}
#[test]
fn six_sheets_partial_receipt_preserves_additional_order_and_physical_shortage() {
    let mut s = fixture();
    s.design = Design {
        parts: vec![part(&s, "large", "ply34", "47", "95", 6)],
        ..Default::default()
    };
    let initial = summary(&s);
    assert_eq!(initial.rows.len(), 1);
    let row = &initial.rows[0];
    assert_eq!(row.required, 6.);
    assert_eq!(row.confirmed_available, 0.);
    assert_eq!(row.to_order, 6.);
    assert!(!row.recorded);
    let mut r = record(&s, row.basis.clone(), 2., 3., 0.);
    s.record_material(r.clone()).unwrap();
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(
        (
            row.confirmed_available,
            row.pending,
            row.physical_shortage,
            row.to_order
        ),
        (2., 3., 4., 1.)
    );
    assert_eq!(row.net_cost_cents, Some(1000));
    r.received_quantity = 1.;
    s.record_material(r.clone()).unwrap();
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(
        (
            row.confirmed_available,
            row.pending,
            row.physical_shortage,
            row.to_order
        ),
        (3., 2., 3., 1.)
    );
    r.ordered_quantity = 4.;
    s.record_material(r).unwrap();
    let a = summary(&s);
    assert_eq!(a.rows[0].to_order, 0.);
    assert_eq!(a.rows[0].physical_shortage, 3.);
    assert_eq!(a.rows[0].net_cost_cents, Some(0));
}
#[test]
fn bulk_confirmation_uses_gross_demand_and_never_adds_planned_owned_again() {
    let mut s = fixture();
    let m = s
        .project
        .materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap();
    m.rough_thickness = l("1");
    m.purchase_allowance_percent = 20.;
    s.project
        .hardwood_purchasing
        .get_mut("poplar")
        .unwrap()
        .price_per_board_foot_cents = Some(800);
    s.project.stocks.retain(|st| st.material_id != "poplar");
    s.project.stocks.push(Stock {
        id: "owned".into(),
        name: "Owned board".into(),
        material_id: "poplar".into(),
        kind: StockKind::Board,
        width: l("1 1/2"),
        length: l("30"),
        available: Some(1),
        price_cents: Some(800),
        price_unit: PriceUnit::BoardFoot,
        package_quantity: 1,
        existing: true,
        supplier: String::new(),
        source: String::new(),
    });
    s.design = Design {
        parts: vec![part(&s, "rails", "poplar", "1 1/2", "30", 10)],
        ..Default::default()
    };
    let a = summary(&s);
    assert_eq!(a.rows.len(), 1);
    let row = &a.rows[0];
    assert_eq!(row.required, 3.75);
    assert_eq!(row.confirmed_available, 0.);
    assert_eq!(row.planned_owned_quantity, 0.3125);
    assert_eq!(row.net_cost_cents, Some(3000));
    s.record_material(record(&s, row.basis.clone(), 1.25, 1., 0.))
        .unwrap();
    let a = summary(&s);
    assert_eq!(a.rows[0].confirmed_available, 1.25);
    assert_eq!(a.rows[0].pending, 1.);
    assert_eq!(a.rows[0].to_order, 1.5);
    assert_eq!(a.rows[0].net_cost_cents, Some(1200));
}
#[test]
fn hardware_confirmations_use_logical_pairs_and_remaining_packages_round_once() {
    let mut s = fixture();
    let id = s.project.hardware_defaults.slide_id.clone().unwrap();
    let h = s.project.hardware.iter_mut().find(|h| h.id == id).unwrap();
    h.package_quantity = 2;
    h.price_cents = Some(7000);
    h.price_unit = PriceUnit::Pair;
    s.design = Design {
        hardware: vec![HardwareUse {
            cabinet_id: "cab".into(),
            hardware_id: id,
            quantity: 6,
            purpose: "Drawer slides".into(),
            ready: true,
        }],
        ..Default::default()
    };
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(row.required, 6.);
    assert_eq!(row.purchase_quantity, 3);
    s.record_material(record(&s, row.basis.clone(), 1., 2., 0.))
        .unwrap();
    let a = summary(&s);
    assert_eq!(a.rows[0].to_order, 3.);
    assert_eq!(a.rows[0].purchase_quantity, 2);
    assert_eq!(a.rows[0].net_cost_cents, Some(14000));
}
#[test]
fn partial_work_counts_instances_and_protects_original_basis_until_explicit_supersede() {
    let mut s = fixture();
    let original = part(&s, "rails", "poplar", "1 1/2", "30", 10);
    s.design = Design {
        parts: vec![original.clone()],
        ..Default::default()
    };
    s.record_part_quantities("rails", 3, 1).unwrap();
    let a = project_work::production_summary(&s.project, &s.design);
    assert_eq!(
        (a.required_parts, a.cut_parts, a.assembled_parts),
        (10, 3, 1)
    );
    assert_eq!(a.cabinets[0].state, ProductionState::Partial);
    assert!(s.record_part_quantities("rails", 2, 1).is_err());
    assert!(s.record_part_quantities("rails", 3, 4).is_err());
    assert!(s.record_part_quantities("rails", 11, 0).is_err());
    s.design.parts[0].length = l("31");
    let fingerprint = s.project.progress["rails"].fingerprint.clone();
    assert!(s.mark_progress("cab", BuildState::Assembled).is_err());
    assert!(s.record_part_quantities("rails", 4, 1).is_err());
    assert_eq!(s.project.progress["rails"].fingerprint, fingerprint);
    s.correct_part_quantities("rails", 2, 1).unwrap();
    assert_eq!(
        s.project.progress["rails"]
            .original
            .as_ref()
            .unwrap()
            .length,
        l("30")
    );
    let a = project_work::production_summary(&s.project, &s.design);
    assert_eq!(a.cut_parts, 0);
    assert_eq!(a.changed_started_parts, 1);
    assert_eq!(a.cabinets[0].state, ProductionState::NeedsAttention);
    assert_eq!(
        s.project.build_history.last().unwrap().cut_quantity,
        Some(3)
    );
    s.supersede_part_progress("rails").unwrap();
    assert_eq!(
        s.project.build_history.last().unwrap().cut_quantity,
        Some(2)
    );
    assert_eq!(
        s.project.build_history.last().unwrap().assembled_quantity,
        Some(1)
    );
    assert_eq!(s.project.build_history.last().unwrap().before, original);
    s.record_part_quantities("rails", 1, 0).unwrap();
    assert_eq!(
        s.project.progress["rails"].fingerprint,
        part_fingerprint(&s.design.parts[0])
    );
}
#[test]
fn status_revisions_keep_handoff_current_but_design_changes_are_named() {
    let mut s = fixture();
    s.record_handoff().unwrap();
    let basis = project_work::source_basis(&s.project);
    assert!(project_work::handoff_is_current(&s.project, &s.design));
    let row = summary(&s).rows.into_iter().next().unwrap();
    s.record_material(record(&s, row.basis, 1., 0., 0.))
        .unwrap();
    assert_eq!(basis, project_work::source_basis(&s.project));
    assert!(project_work::handoff_is_current(&s.project, &s.design));
    let part = s
        .design
        .parts
        .iter()
        .find(|p| p.ready && p.name.to_lowercase().contains("bottom"))
        .unwrap()
        .clone();
    s.record_part_quantities(&part.id, 1, 0).unwrap();
    assert_eq!(basis, project_work::source_basis(&s.project));
    s.project.rooms[0].runs[0].cabinets[0].width = l("37");
    s.design = crate::engine::calculate(&s.project);
    assert!(!project_work::handoff_is_current(&s.project, &s.design));
    assert!(
        project_work::handoff_changes(&s.project, &s.design)
            .iter()
            .any(|p| p.cut_quantity > 0)
    );
}
#[test]
fn invalid_supply_facts_are_rejected_and_incompatible_snapshots_survive_roundtrip() {
    let mut s = fixture();
    s.design = Design {
        parts: vec![part(&s, "large", "ply34", "47", "95", 6)],
        ..Default::default()
    };
    let basis = summary(&s).rows[0].basis.clone();
    let good = record(&s, basis, 2., 3., 0.);
    for (a, o, r) in [
        (-1., 0., 0.),
        (0.5, 0., 0.),
        (0., 1., 2.),
        (f64::NAN, 0., 0.),
    ] {
        let mut bad = good.clone();
        bad.available_quantity = a;
        bad.ordered_quantity = o;
        bad.received_quantity = r;
        assert!(s.record_material(bad).is_err());
    }
    s.record_material(good.clone()).unwrap();
    let mut duplicate = good;
    duplicate.id = "duplicate".into();
    assert!(s.record_material(duplicate).is_err());
    s.project
        .materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = l("5/8");
    let a = summary(&s);
    assert!(a.rows.is_empty());
    assert!(a.issues.iter().any(|i| i.contains("historical")));
    let text = serde_json::to_string(&s.project).unwrap();
    let p = persistence::parse_project(&text).unwrap();
    assert_eq!(p.material_records, s.project.material_records);
}
#[test]
fn facts_survive_design_undo_save_and_reopen_without_becoming_design_undo_steps() {
    let mut s = fixture();
    let mut changed = s.project.clone();
    changed.name = "New label".into();
    s.apply(s.preview_project(changed)).unwrap();
    let row = summary(&s).rows.into_iter().next().unwrap();
    s.record_material(record(&s, row.basis, 1., 3., 1.))
        .unwrap();
    let part = s.design.parts.iter().find(|p| p.ready).unwrap().clone();
    s.record_part_quantities(&part.id, 1, 0).unwrap();
    s.record_handoff().unwrap();
    let facts = (
        s.project.material_records.clone(),
        s.project.progress.clone(),
        s.project.workshop_handoff.clone(),
    );
    assert!(s.undo());
    assert_eq!(
        facts,
        (
            s.project.material_records.clone(),
            s.project.progress.clone(),
            s.project.workshop_handoff.clone()
        )
    );
    assert!(s.redo());
    let path = std::env::temp_dir().join(format!("project-work-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    let p = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(p, s.project);
}
#[test]
fn scoped_confirmations_never_credit_each_child_or_independent_scope() {
    let mut s = fixture();
    s.design = Design {
        parts: vec![part(&s, "large", "ply34", "47", "95", 6)],
        ..Default::default()
    };
    let row = summary(&s).rows.into_iter().next().unwrap();
    s.record_material(record(&s, row.basis.clone(), 2., 3., 0.))
        .unwrap();
    let (p, d) =
        crate::application::scoped_export(&s.project, &s.design, "cabinet", "cab").unwrap();
    assert!(p.material_records.is_empty());
    let c = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &c);
    let a = project_work::procurement(&p, &d, &c, &e, "cab");
    assert_eq!(a.rows[0].confirmed_available, 0.);
    assert_eq!(a.rows[0].to_order, 6.);
    let mut r = record(&s, row.basis, 1., 0., 0.);
    r.id = "cabinet-only".into();
    r.scope_id = "cab".into();
    s.record_material(r).unwrap();
    assert_eq!(summary(&s).rows[0].confirmed_available, 2.);
}
#[test]
fn version_two_progress_migrates_without_fabricating_material_records() {
    let mut p = fixture().project().clone();
    p.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    let mut s = Session::new(p);
    let part = s.design.parts.iter().find(|p| p.ready).unwrap().clone();
    s.mark_progress(&part.id, BuildState::Cut).unwrap();
    s.project.build_history.push(BuildChange {
        revision: s.project.revision,
        part_id: part.id.clone(),
        before: part.clone(),
        after: None,
        state: BuildState::Cut,
        cut_quantity: None,
        assembled_quantity: None,
    });
    let mut value = serde_json::to_value(&s.project).unwrap();
    value["format_version"] = 2.into();
    support::pre_v5(&mut value);
    let obj = value.as_object_mut().unwrap();
    for key in [
        "hardwood_purchasing",
        "material_records",
        "workshop_handoff",
        "operating_clearances",
    ] {
        obj.remove(key);
    }
    for record in value["progress"].as_object_mut().unwrap().values_mut() {
        let record = record.as_object_mut().unwrap();
        record.remove("cut_quantity");
        record.remove("assembled_quantity");
    }
    for change in value["build_history"].as_array_mut().unwrap() {
        let o = change.as_object_mut().unwrap();
        o.remove("cut_quantity");
        o.remove("assembled_quantity");
    }
    let p = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(p.build_history[0].before, part);
    assert_eq!(p.build_history[0].state, BuildState::Cut);
    assert_eq!(p.format_version, 11);
    assert!(p.material_records.is_empty());
    assert!(p.workshop_handoff.is_none());
    assert_eq!(
        p.progress[&part.id].quantities(part.quantity),
        (part.quantity, 0)
    );
    assert!(
        p.hardwood_purchasing
            .values()
            .all(|v| v.mode == HardwoodMode::MeasuredBoards)
    );
}
#[test]
fn cabinet_import_remaps_purchasing_and_clearance_evidence_without_physical_facts() {
    let mut source = fixture();
    source
        .project
        .hardwood_purchasing
        .get_mut("poplar")
        .unwrap()
        .price_per_board_foot_cents = Some(900);
    source
        .project
        .operating_clearances
        .push(OperatingClearance {
            id: "clearance".into(),
            cabinet_id: "cab".into(),
            side: ClearanceSide::Left,
            adjacent_object_id: None,
            reserved_width: l("1"),
            required_gap: l("1/2"),
            opening_degrees: Some(110),
            pull_projection: l("1"),
            source: "Hinge manual".into(),
            applicability: "Test front/pull".into(),
            site_condition: "Left wall".into(),
            verified_input_basis: Some("old-site-basis".into()),
        });
    let doc = persistence::cabinet_document(&source.project, "cab").unwrap();
    let doc = persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap();
    assert_eq!(doc.operating_clearances.len(), 1);
    let destination = fixture();
    let room = destination.project.rooms[0].id.clone();
    let preview = destination
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room, "run")
        .unwrap();
    let imported = preview.project.rooms[0].runs[0].cabinets.last().unwrap();
    assert_ne!(imported.id, "cab");
    let clearance = preview
        .project
        .operating_clearances
        .iter()
        .find(|c| c.cabinet_id == imported.id)
        .unwrap();
    assert!(clearance.verified_input_basis.is_none());
    assert_eq!(clearance.source, "Hinge manual");
    assert!(preview.project.material_records.is_empty());
    assert!(preview.project.progress.is_empty());
    assert!(
        preview
            .project
            .hardwood_purchasing
            .iter()
            .any(|(id, v)| id != "poplar" && v.price_per_board_foot_cents == Some(900))
    );
}
#[test]
fn package_pricing_does_not_turn_logical_confirmed_supply_into_package_counts() {
    let mut s = fixture();
    let id = s.project.hardware_defaults.pull_id.clone().unwrap();
    let h = s.project.hardware.iter_mut().find(|h| h.id == id).unwrap();
    h.price_unit = PriceUnit::Package;
    h.package_quantity = 10;
    h.price_cents = Some(1500);
    s.design = Design {
        hardware: vec![HardwareUse {
            cabinet_id: "cab".into(),
            hardware_id: id,
            quantity: 26,
            purpose: "Pulls".into(),
            ready: true,
        }],
        ..Default::default()
    };
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(project_work::supply_unit(&row.basis), "each");
    assert_eq!(row.required, 26.);
    assert_eq!(row.purchase_quantity, 3);
    s.record_material(record(&s, row.basis.clone(), 6., 10., 0.))
        .unwrap();
    let a = summary(&s);
    assert_eq!(a.rows[0].to_order, 10.);
    assert_eq!(a.rows[0].purchase_quantity, 1);
    assert_eq!(a.rows[0].net_cost_cents, Some(1500));
    s.design.hardware[0].quantity = 5;
    let a = summary(&s);
    assert_eq!(a.rows[0].surplus, 11.);
    assert_eq!(a.rows[0].physical_shortage, 0.);
    assert_eq!(a.rows[0].to_order, 0.);
}
#[test]
fn remaining_sheet_purchase_keeps_whole_selling_packages_visible() {
    let mut s = fixture();
    s.project.stocks.retain(|st| st.material_id == "ply34");
    let stock = &mut s.project.stocks[0];
    stock.width = l("20");
    stock.length = l("20");
    stock.package_quantity = 2;
    stock.price_unit = PriceUnit::Package;
    stock.price_cents = Some(1000);
    s.design = Design {
        parts: vec![part(&s, "sides", "ply34", "19", "19", 6)],
        ..Default::default()
    };
    let row = summary(&s).rows.remove(0);
    assert_eq!(row.required, 6.);
    s.record_material(record(&s, row.basis, 1., 2., 0.))
        .unwrap();
    let row = summary(&s).rows.remove(0);
    assert_eq!(row.to_order, 3.);
    assert_eq!(row.purchase_quantity, 2);
    assert_eq!(row.purchase_coverage, 4.);
    assert_eq!(row.net_cost_cents, Some(2000));
    assert!(project_work::purchase_instruction(&row).contains("Buy 4 sheets · 2 package(s) × 2"));
}
fn stock_for_sheet(
    s: &Session,
    id: &str,
    name: &str,
    price: Option<i64>,
    available: Option<u32>,
    package: u32,
    existing: bool,
) -> Stock {
    let mut stock = s
        .project
        .stocks
        .iter()
        .find(|st| st.material_id == "ply34")
        .unwrap()
        .clone();
    stock.id = id.into();
    stock.name = name.into();
    stock.width = l("20");
    stock.length = l("20");
    stock.price_cents = price;
    stock.available = available;
    stock.package_quantity = package;
    stock.price_unit = if package > 1 {
        PriceUnit::Package
    } else {
        PriceUnit::Each
    };
    stock.existing = existing;
    stock
}
#[test]
fn owned_first_and_offcut_are_not_supplier_offers_after_confirmations() {
    let mut s = fixture();
    let owned = stock_for_sheet(
        &s,
        "aaa-owned",
        "Owned replacement valuation",
        Some(99900),
        Some(6),
        1,
        true,
    );
    let supplier = stock_for_sheet(
        &s,
        "zzz-supplier",
        "Supplier sheet",
        Some(1200),
        Some(6),
        1,
        false,
    );
    let mut offcut = owned.clone();
    offcut.id = "aaa-offcut".into();
    offcut.name = "Unique offcut".into();
    offcut.kind = StockKind::Offcut;
    offcut.price_cents = Some(1);
    offcut.available = Some(1);
    offcut.existing = false;
    s.project.stocks = vec![owned, supplier, offcut];
    s.design = Design {
        parts: vec![part(&s, "six", "ply34", "19", "19", 6)],
        ..Default::default()
    };
    let row = summary(&s).rows.remove(0);
    assert_eq!(row.required, 6.);
    assert_eq!(row.offers.len(), 1);
    assert_eq!(row.offers[0].stock_id, "zzz-supplier");
    assert_eq!(row.net_cost_cents, Some(7200));
    assert!(!row.name.contains("Owned"));
    s.record_material(record(&s, row.basis, 2., 3., 0.))
        .unwrap();
    let row = summary(&s).rows.remove(0);
    assert_eq!(row.to_order, 1.);
    assert_eq!(row.net_cost_cents, Some(1200));
    assert_eq!(row.offers[0].physical_coverage, 1.);
    assert!(project_work::purchase_instruction(&row).contains("Supplier sheet"));
}
#[test]
fn finite_interchangeable_offers_keep_distinct_packages_costs_and_ignore_id_order() {
    let mut s = fixture();
    let owned = stock_for_sheet(&s, "a-owned", "Owned sheets", Some(1), Some(6), 1, true);
    let cheap = stock_for_sheet(
        &s,
        "b-cheap",
        "Two-sheet packs",
        Some(1000),
        Some(2),
        2,
        false,
    );
    let dear = stock_for_sheet(&s, "c-dear", "Dearer sheets", Some(900), Some(4), 1, false);
    s.project.stocks = vec![owned, cheap, dear];
    s.design = Design {
        parts: vec![part(&s, "six", "ply34", "19", "19", 6)],
        ..Default::default()
    };
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(row.required, 6.);
    assert_eq!(row.purchase_coverage, 6.);
    assert_eq!(row.net_cost_cents, Some(4600));
    assert_eq!(row.unfulfilled_order, 0.);
    assert_eq!(row.offers.len(), 2);
    assert_eq!(row.offers[0].purchase_quantity, 1);
    assert_eq!(row.offers[0].package_size, 2);
    assert_eq!(row.offers[1].purchase_quantity, 4);
    assert_eq!(row.offers[1].physical_coverage, 4.);
    let label = project_work::purchase_instruction(row);
    assert!(label.contains("Two-sheet packs"));
    assert!(label.contains("Dearer sheets"));
    assert!(label.contains("1 package(s) × 2"));
    for stock in &mut s.project.stocks {
        stock.id = format!(
            "reversed-{}",
            if stock.name == "Owned sheets" {
                3
            } else if stock.name == "Two-sheet packs" {
                2
            } else {
                1
            }
        );
    }
    s.project.stocks.reverse();
    let b = summary(&s);
    assert_eq!(b.rows[0].required, 6.);
    assert_eq!(b.rows[0].net_cost_cents, Some(4600));
    assert_eq!(b.rows[0].purchase_coverage, 6.);
    assert_eq!(
        b.rows[0]
            .offers
            .iter()
            .map(|o| (&o.name, o.purchase_quantity, o.physical_coverage))
            .collect::<Vec<_>>(),
        row.offers
            .iter()
            .map(|o| (&o.name, o.purchase_quantity, o.physical_coverage))
            .collect::<Vec<_>>()
    );
}
#[test]
fn insufficient_whole_package_availability_is_explicit_and_unknown_price_is_not_zero() {
    let mut s = fixture();
    let owned = stock_for_sheet(&s, "a-owned", "Owned", Some(0), Some(6), 1, true);
    let finite = stock_for_sheet(
        &s,
        "b-offer",
        "One complete two-sheet pack",
        Some(1000),
        Some(3),
        2,
        false,
    );
    s.project.stocks = vec![owned, finite];
    s.design = Design {
        parts: vec![part(&s, "six", "ply34", "19", "19", 6)],
        ..Default::default()
    };
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(row.purchase_coverage, 2.);
    assert_eq!(row.unfulfilled_order, 4.);
    assert_eq!(row.net_cost_cents, None);
    assert_eq!(a.total_cost_cents, None);
    assert_eq!(a.known_cost_cents, 1000);
    assert!(
        a.issues
            .iter()
            .any(|issue| issue.contains("feasible supplier offer"))
    );
    let unknown = stock_for_sheet(&s, "c-unpriced", "Unpriced sheets", None, Some(4), 1, false);
    s.project.stocks.push(unknown);
    let a = summary(&s);
    let row = &a.rows[0];
    assert_eq!(row.purchase_coverage, 6.);
    assert_eq!(row.unfulfilled_order, 0.);
    assert_eq!(row.net_cost_cents, None);
    assert_eq!(a.total_cost_cents, None);
    assert_eq!(a.known_cost_cents, 1000);
    s.project.stocks.last_mut().unwrap().price_cents = Some(0);
    let a = summary(&s);
    assert_eq!(a.rows[0].net_cost_cents, Some(1000));
    assert_eq!(a.rows[0].purchase_coverage, 6.);
}
#[test]
fn cabinet_import_preserves_implicit_and_explicit_purchasing_intent_in_both_directions() {
    for destination_measured in [true, false] {
        let mut s = fixture();
        s.project.hardwood_purchasing.clear();
        if destination_measured {
            s.project.hardwood_purchasing.insert(
                "poplar".into(),
                HardwoodPurchasing {
                    mode: HardwoodMode::MeasuredBoards,
                    ..Default::default()
                },
            );
        }
        let before = s.project.clone();
        let mut doc = persistence::cabinet_document(&s.project, "cab").unwrap();
        doc.cabinet.name = "Imported purchasing choice".into();
        doc.hardwood_purchasing.clear();
        if !destination_measured {
            doc.hardwood_purchasing.insert(
                "poplar".into(),
                HardwoodPurchasing {
                    mode: HardwoodMode::MeasuredBoards,
                    ..Default::default()
                },
            );
        }
        let input = serde_json::to_string(&doc).unwrap();
        let preview = s
            .preview_import(&input, &s.project.rooms[0].id, "run")
            .unwrap();
        assert_eq!(
            preview.project.hardwood_purchasing.get("poplar"),
            before.hardwood_purchasing.get("poplar")
        );
        assert_eq!(
            preview.project.bulk_hardwood("poplar").is_some(),
            !destination_measured
        );
        let imported = preview.project.rooms[0].runs[0]
            .cabinets
            .iter()
            .find(|c| c.id != "cab")
            .unwrap();
        let material = &preview.project.profile(imported).unwrap().frame_material;
        assert_ne!(
            material, "poplar",
            "Conflicting effective assumptions need an independent material identity"
        );
        assert_eq!(
            preview.project.bulk_hardwood(material).is_some(),
            destination_measured
        );
        assert_eq!(
            s.project, before,
            "Import preview leaves the destination unchanged"
        );
    }
}
