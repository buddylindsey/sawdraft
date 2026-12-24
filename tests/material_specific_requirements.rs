//! #54: physical demand and shop facts through accepted Session/report inputs.
use sawdraft::{
    appliances,
    application::{PurchaseBasis, ReportSource, Session},
    construction::MaterialRole,
    defaults,
    measure::Length,
    model::*,
    project_work::{self, ProcurementSummary},
};
#[path = "support/cut_accounting.rs"]
mod cut_accounting;

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.id = "material-demand".into();
    p.rooms[0].ceiling = l("108");
    p.rooms[0].width = l("300");
    let mut run = Run::new("Controlled wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("240");
    run.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![run];
    p.cutting.trim = l("1/4");
    p.cutting.kerf = l("1/8");
    p.cutting.max_panel_width = l("48");
    p.cutting.max_panel_length = l("96");
    p.cutting.use_offcuts = true;
    for profile in &mut p.profiles {
        profile.edge_allowance = Length::ZERO;
    }
    for (id, thickness) in [("birch", "3/4"), ("walnut", "3/4"), ("walnut-thin", "1/2")] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = id.into();
        // Identical labels deliberately cannot serve as physical identity.
        m.name = "Cabinet plywood".into();
        m.thickness = l(thickness);
        m.purchase_allowance_percent = 0.;
        p.materials.push(m);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply34")
            .unwrap()
            .clone();
        stock.id = format!("offer-{id}");
        stock.material_id = id.into();
        stock.width = l("48");
        stock.length = l("96");
        stock.price_unit = PriceUnit::Package;
        stock.package_quantity = 2;
        stock.price_cents = Some(if id == "birch" { 10000 } else { 18000 });
        stock.available = None;
        stock.existing = false;
        p.stocks.push(stock);
    }
    p.plywood_families.push(PlywoodFamily {
        id: "walnut-family".into(),
        name: "Walnut".into(),
        appearance: None,
        variants: vec![
            PlywoodVariant {
                nominal_thickness: l("3/4"),
                material_id: "walnut".into(),
            },
            PlywoodVariant {
                nominal_thickness: l("1/2"),
                material_id: "walnut-thin".into(),
            },
        ],
    });
    p
}

// Verified test panels are explicit resolved parts, not manufactured by mutating Design.
fn panel(p: &mut Project, id: &str, material: &str, offset: i64) {
    let run = &mut p.rooms[0].runs[0];
    let mut opening = appliances::preset(ApplianceKind::Other, run, 0, Length::whole(offset));
    opening.id = id.into();
    opening.model = "Controlled test appliance".into();
    opening.source = "Synthetic installation envelope for panel-demand test".into();
    opening.body_width = Some(opening.width);
    opening.body_height = Some(opening.height);
    opening.body_depth = Some(opening.depth);
    opening.clearance_left = Some(Length::ZERO);
    opening.clearance_right = Some(Length::ZERO);
    opening.clearance_top = Some(Length::ZERO);
    opening.clearance_back = Some(Length::ZERO);
    opening.clearances_verified = true;
    opening.enclosure_panels.push(EnclosurePanel {
        id: format!("panel-{id}"),
        side: Alignment::Left,
        material_id: material.into(),
        height: l("80"),
        depth: l("40"),
        mount_height: Length::ZERO,
        verified: true,
        source: "Controlled test blank: 40 by 80, no allowance".into(),
    });
    run.appliance_openings.push(opening);
}
fn apply(s: &mut Session, p: Project) {
    let preview = s.preview_project(p);
    assert!(
        preview.blocking_errors().is_empty(),
        "fixture edit: {:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
fn buying(source: &ReportSource) -> ProcurementSummary {
    let c = source.calculations().unwrap();
    cut_accounting::reconcile(source.project(), source.design(), &c.cuts).unwrap();
    project_work::procurement(
        source.project(),
        source.design(),
        &c.cuts,
        &c.estimate,
        &source.key().scope_id,
    )
}
fn owned(p: &Project) -> Stock {
    let mut s = p
        .stocks
        .iter()
        .find(|s| s.id == "offer-birch")
        .unwrap()
        .clone();
    s.id = "physical-birch-offcut".into();
    s.kind = StockKind::Offcut;
    s.existing = true;
    s.available = Some(1);
    s.package_quantity = 1;
    s.price_unit = PriceUnit::Each;
    s
}
fn assert_owned(s: &Session, expected: &Stock) {
    assert_eq!(
        s.project().stocks.iter().find(|x| x.id == expected.id),
        Some(expected),
        "physical offcut must survive design Undo with its original wood and dimensions"
    );
}

#[test]
fn resolved_large_blanks_separate_wood_and_thickness_and_round_shared_offers() {
    let mut p = fixture();
    panel(&mut p, "b", "birch", 10);
    panel(&mut p, "w", "walnut", 60);
    panel(&mut p, "t", "walnut-thin", 110);
    let s = Session::new(p);
    let source = s.report_source();
    assert_eq!(source.design().parts.len(), 3);
    for part in &source.design().parts {
        assert_eq!(
            (part.width, part.length, part.quantity),
            (l("40"), l("80"), 1)
        );
        assert!(part.ready);
    }
    let cuts = &source.calculations().unwrap().cuts;
    assert!(cuts.exclusions.is_empty(), "{:?}", cuts.exclusions);
    // Each 3200-square-inch blank fits one trimmed 48x96 sheet; no two fit.
    assert_eq!(cuts.sheets.len(), 3);
    for (id, thickness) in [("birch", "3/4"), ("walnut", "3/4"), ("walnut-thin", "1/2")] {
        let plans: Vec<_> = cuts.sheets.iter().filter(|s| s.material_id == id).collect();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].thickness, l(thickness));
        assert_eq!(plans[0].placements.len(), 1);
        assert!(!plans[0].placements[0].rotated);
        assert!(plans[0].cuts.iter().all(|c| c.kerf == l("1/8")));
    }
    let rows = buying(&source);
    assert_eq!(rows.rows.len(), 3);
    for row in &rows.rows {
        assert_eq!(
            (
                row.required,
                row.confirmed_available,
                row.pending,
                row.to_order
            ),
            (1., 0., 0., 1.)
        );
        assert_eq!((row.purchase_quantity, row.purchase_coverage), (1, 2.));
    }
    assert_eq!(
        source.calculations().unwrap().estimate.purchase_total_cents,
        Some(46000),
        "estimate issues: {:?}; design: {:?}",
        source.calculations().unwrap().estimate.issues,
        source.design().issues
    );
    assert_eq!(rows.total_cost_cents, Some(46000));
}

#[test]
fn offcuts_entered_after_a_material_change_survive_design_undo_and_redo() {
    let mut p = fixture();
    panel(&mut p, "b", "birch", 10);
    let mut s = Session::new(p);
    let original = s.design().parts[0].clone();
    s.record_part_quantities(&original.id, 1, 0).unwrap();
    let basis = buying(&s.report_source()).rows[0].basis.clone();
    s.record_material(MaterialRecord {
        id: "birch-receipt".into(),
        scope_id: s.project().id.clone(),
        basis,
        available_quantity: 0.,
        ordered_quantity: 2.,
        received_quantity: 1.,
        source: "Controlled birch receipt".into(),
        recorded_revision: 0,
    })
    .unwrap();
    s.record_handoff().unwrap();
    let facts = (
        s.project().progress.clone(),
        s.project().material_records.clone(),
        s.project().workshop_handoff.clone(),
    );
    let mut next = s.project().clone();
    next.rooms[0].runs[0].appliance_openings[0].enclosure_panels[0].material_id = "walnut".into();
    apply(&mut s, next);
    let offcut = owned(s.project());
    let mut next = s.project().clone();
    next.stocks.push(offcut.clone());
    apply(&mut s, next);
    let source = s.report_source();
    let rows = buying(&source);
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(
        (
            rows.rows[0].required,
            rows.rows[0].confirmed_available,
            rows.rows[0].pending,
            rows.rows[0].to_order
        ),
        (1., 0., 0., 1.)
    );
    assert!(rows.issues.iter().any(|x| x.contains("historical")));
    assert!(
        source
            .calculations()
            .unwrap()
            .cuts
            .sheets
            .iter()
            .all(|x| x.material_id == "walnut" && !x.existing)
    );
    assert_eq!(
        project_work::production_summary(s.project(), s.design()).cut_parts,
        0
    );
    // Undo is design history, not an implicit disposal of the recorded offcut.
    assert!(s.undo());
    assert_owned(&s, &offcut);
    if s.design().parts[0].material_id == "walnut" {
        assert!(s.undo());
    }
    assert_eq!(s.design().parts[0].material_id, "birch");
    assert_owned(&s, &offcut);
    assert_eq!(
        (
            s.project().progress.clone(),
            s.project().material_records.clone(),
            s.project().workshop_handoff.clone()
        ),
        facts
    );
    assert_eq!(
        project_work::production_summary(s.project(), s.design()).cut_parts,
        1
    );
    assert!(s.redo());
    assert_owned(&s, &offcut);
    assert_eq!(
        s.project().progress[&original.id]
            .original
            .as_ref()
            .unwrap(),
        &original
    );
}

#[test]
fn changing_catalog_thickness_cannot_relabel_an_existing_physical_offcut() {
    let mut p = fixture();
    panel(&mut p, "b", "birch", 10);
    let offcut = owned(&p);
    p.stocks.push(offcut.clone());
    let mut s = Session::new(p);
    let old_source = s.report_source();
    assert_eq!(
        old_source.calculations().unwrap().cuts.sheets[0].stock_id,
        offcut.id
    );
    let mut next = s.project().clone();
    next.materials
        .iter_mut()
        .find(|m| m.id == "birch")
        .unwrap()
        .thickness = l("23/32");
    let preview = s.preview_project(next);
    // A safe rejection is permitted for editing a physical identity in place;
    // accepting it must preserve the original supply basis instead of relabeling wood.
    if let Err(error) = s.apply(preview) {
        let reason = error.to_lowercase();
        assert!(
            reason.contains("offcut") || reason.contains("physical") || reason.contains("owned"),
            "rejection must identify physical supply, not an unrelated fixture error: {error}"
        );
        assert_eq!(s.project(), old_source.project());
        return;
    }
    let source = s.report_source();
    assert_eq!(source.design().parts[0].thickness, l("23/32"));
    let cuts = &source.calculations().unwrap().cuts;
    assert!(
        cuts.sheets.iter().all(|x| x.stock_id != offcut.id),
        "old 3/4-inch offcut must not satisfy new 23/32-inch demand"
    );
    assert_eq!(cuts.sheets.len(), 1);
    assert!(!cuts.sheets[0].existing);
    let original_line = old_source
        .calculations()
        .unwrap()
        .estimate
        .lines
        .iter()
        .find(|line| line.id == offcut.id)
        .unwrap();
    assert_eq!(
        project_work::requirement_basis(source.project(), original_line),
        project_work::requirement_basis(old_source.project(), original_line),
        "retained offcut must still describe its original physical thickness and size"
    );
    let rows = buying(&source);
    assert_eq!(
        (
            rows.rows[0].required,
            rows.rows[0].planned_owned_quantity,
            rows.rows[0].to_order
        ),
        (1., 0., 1.)
    );
    assert_eq!(
        old_source.calculations().unwrap().cuts.sheets[0].thickness,
        l("3/4")
    );
    assert!(s.undo());
    assert_owned(&s, &offcut);
}

#[test]
fn independent_cabinet_and_wall_demand_use_shared_offers_and_scope_local_confirmations() {
    let mut p = fixture();
    // Small open uppers have four case blanks each: two 11.25x12 sides and two
    // 10.5x11.25 top/bottom blanks. Both cabinets' case blanks fit one sheet.
    for (id, offset) in [("a", 0), ("b", 30)] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = Length::whole(offset);
        c.width = l("12");
        c.height = l("12");
        c.depth = l("12");
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        c.sections[0].shelves.clear();
        c.plywood_context.insert(
            MaterialRole::Case,
            PlywoodChoice::MaterialId("walnut".into()),
        );
        p.rooms[0].runs[0].cabinets.push(c);
    }
    let mut other = Run::new("Birch wall", RunKind::Wall);
    other.id = "other-wall".into();
    other.length = l("120");
    other.y = l("120");
    let mut birch = p.rooms[0].runs[0].cabinets[0].clone();
    birch.id = "c".into();
    birch.plywood_context.insert(
        MaterialRole::Case,
        PlywoodChoice::MaterialId("birch".into()),
    );
    // A copied section still needs its own stable identity.
    for section in &mut birch.sections {
        section.id = format!("other-{}", section.id);
        for front in &mut section.fronts {
            front.id = format!("other-{}", front.id);
        }
    }
    other.cabinets.push(birch);
    p.rooms[0].runs.push(other);
    let mut s = Session::new(p);
    let whole = s.report_source();
    let rows = buying(&whole);
    let row = rows.rows.iter().find(|r| matches!(&r.basis, SupplyBasis::Sheet { material_id, .. } if material_id == "walnut")).unwrap();
    assert_eq!(
        (row.required, row.purchase_quantity, row.purchase_coverage),
        (1., 1, 2.)
    );
    s.record_material(MaterialRecord {
        id: "project-only".into(),
        scope_id: s.project().id.clone(),
        basis: row.basis.clone(),
        available_quantity: 1.,
        ordered_quantity: 3.,
        received_quantity: 1.,
        source: "Project stock check".into(),
        recorded_revision: 0,
    })
    .unwrap();
    let whole = s.report_source();
    let rows = buying(&whole);
    let row = rows.rows.iter().find(|r| r.id == "offer-walnut").unwrap();
    assert_eq!(
        (
            row.required,
            row.confirmed_available,
            row.pending,
            row.physical_shortage,
            row.to_order,
            row.surplus
        ),
        (1., 2., 2., 0., 0., 3.)
    );
    for (kind, id) in [("run", "wall"), ("cabinet", "a"), ("cabinet", "b")] {
        let scope = whole
            .with_scope(kind, id, id, PurchaseBasis::IndependentScope)
            .unwrap();
        let rows = buying(&scope);
        assert!(
            !scope
                .design()
                .parts
                .iter()
                .any(|part| part.material_id == "birch"),
            "independent scope must exclude the other wall's material demand"
        );
        if kind == "cabinet" {
            assert!(
                scope
                    .design()
                    .parts
                    .iter()
                    .all(|part| part.cabinet_id == id)
            );
        }
        let row = rows.rows.iter().find(|r| r.id == "offer-walnut").unwrap();
        assert_eq!(
            (
                row.required,
                row.confirmed_available,
                row.pending,
                row.to_order
            ),
            (1., 0., 0., 1.)
        );
        assert_eq!(
            (
                row.purchase_quantity,
                row.purchase_coverage,
                row.net_cost_cents
            ),
            (1, 2., Some(18000))
        );
        assert_eq!(scope.project().stocks, whole.project().stocks);
    }
}
