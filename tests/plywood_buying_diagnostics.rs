use sawdraft::{
    application::{PurchaseBasis, ReportSource, Session},
    construction::MaterialRole,
    defaults,
    model::*,
};

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Buying", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("affected", "0"), ("sound", "40")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.width = l("30");
        c.mounting_fasteners = Some(4);
        c.offset = l(offset);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    for (id, nominal, actual) in [
        ("walnut-case", "3/4", "23/32"),
        ("walnut-back", "1/4", "7/32"),
    ] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = id.into();
        m.name = "Same display label".into();
        m.thickness = l(actual);
        m.nominal = nominal.into();
        p.materials.push(m);
        let mut s = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply34")
            .unwrap()
            .clone();
        s.id = format!("stock-{id}");
        s.material_id = id.into();
        s.name = "Same display label".into();
        p.stocks.push(s);
    }
    p.plywood_families.push(PlywoodFamily {
        id: "walnut".into(),
        name: "Same display label".into(),
        variants: vec![
            PlywoodVariant {
                nominal_thickness: l("3/4"),
                material_id: "walnut-case".into(),
            },
            PlywoodVariant {
                nominal_thickness: l("1/4"),
                material_id: "walnut-back".into(),
            },
        ],
        appearance: None,
    });
    p.cabinet_mut("affected").unwrap().plywood_general_id = Some("walnut".into());
    for offer in p.hardwood_purchasing.values_mut() {
        offer.mode = HardwoodMode::MeasuredBoards;
    }
    for s in &mut p.stocks {
        s.price_cents = Some(1000);
    }
    for h in &mut p.hardware {
        h.price_cents = Some(100);
    }
    p
}
use sawdraft::measure::Length;
// Proposed derived API, re-exported from application:
// ReportSource::plywood_buying_diagnostics() -> Result<Vec<PlywoodBuyingDiagnostic>, String>.
// PlywoodBuyingDiagnostic { problem: PlywoodBuyingProblem, affected: Vec<...> }.
// Each affected row has String owner_id, cabinet_id, part_id, role, and u32 quantity.
// owner_id is the logical construction root; cabinet_id is the physical component.
// Rows include dependent provisional geometry, not only the unresolved material itself.
// PlywoodBuyingProblem (Debug + PartialEq) has the three variants used below.
// Group rows by the typed repair key; do not duplicate the same part within a key.
// This is a scoped view over captured/lazy calculations, not persisted project data.
use sawdraft::application::{PlywoodBuyingDiagnostic, PlywoodBuyingProblem};
use std::collections::BTreeMap;

fn diagnostics(source: &ReportSource) -> Vec<PlywoodBuyingDiagnostic> {
    source.plywood_buying_diagnostics().unwrap()
}
fn apply(s: &mut Session, p: Project) {
    let preview = s.preview_project(p);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
fn missing_case(p: &mut Project) {
    p.plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .variants
        .retain(|v| v.nominal_thickness != l("3/4"));
}
fn no_offer(p: &mut Project) {
    p.stocks.retain(|s| s.material_id != "walnut-case");
}
fn price(p: &mut Project, amount: Option<i64>) {
    p.stocks
        .iter_mut()
        .find(|s| s.id == "stock-walnut-case")
        .unwrap()
        .price_cents = amount;
}
fn affected_rows(d: &PlywoodBuyingDiagnostic) -> BTreeMap<String, u32> {
    let mut rows = BTreeMap::new();
    for a in &d.affected {
        assert!(a.quantity > 0);
        assert!(
            rows.insert(a.part_id.clone(), a.quantity).is_none(),
            "duplicate demand"
        );
    }
    rows
}
fn case_rows(r: &ReportSource) -> BTreeMap<String, u32> {
    r.design()
        .parts
        .iter()
        .filter(|p| {
            p.cabinet_id == "affected"
                && matches!(p.role.as_str(), "case-side" | "case-bottom" | "case-top")
        })
        .map(|p| (p.id.clone(), p.quantity))
        .collect()
}
fn material_rows(r: &ReportSource) -> BTreeMap<String, u32> {
    r.design()
        .parts
        .iter()
        .filter(|p| p.material_id == "walnut-case")
        .map(|p| (p.id.clone(), p.quantity))
        .collect()
}
fn assert_held(r: &ReportSource, rows: &BTreeMap<String, u32>) {
    let c = r.calculations().unwrap();
    for (id, qty) in rows {
        assert_eq!(
            c.cuts
                .exclusions
                .iter()
                .filter(|e| &e.part_id == id)
                .map(|e| e.quantity)
                .sum::<u32>(),
            *qty
        );
        assert!(
            !c.cuts
                .sheets
                .iter()
                .chain(&c.cuts.boards)
                .flat_map(|s| &s.placements)
                .any(|p| &p.part_id == id)
        );
        assert!(!c.cuts.schedule_only.iter().any(|p| &p.part_id == id));
    }
    assert_eq!(c.estimate.purchase_total_cents, None);
    assert!(c.estimate.known_purchase_cents > 0);
}
fn assert_contributors(r: &ReportSource, d: &PlywoodBuyingDiagnostic) {
    assert!(!d.affected.is_empty());
    for a in &d.affected {
        let p = r
            .design()
            .parts
            .iter()
            .find(|p| p.id == a.part_id)
            .expect("real part ID");
        assert_eq!(a.cabinet_id, p.cabinet_id);
        assert_eq!(a.role, p.role);
        assert_eq!(a.quantity, p.quantity);
        assert_eq!(
            a.owner_id,
            r.project()
                .construction(r.project().cabinet(&p.cabinet_id).unwrap().2)
                .unwrap()
                .owner()
                .root()
                .id
        );
    }
}

#[test]
fn missing_variant_retains_exact_requirement_dependencies_and_ignores_unused_roles() {
    let mut s = Session::new(fixture());
    let complete = s.report_source();
    assert!(!complete.calculations_ready());
    // The family has no drawer variants, but both cabinets have open fronts.
    assert!(diagnostics(&complete).is_empty());
    assert!(
        complete
            .calculations()
            .unwrap()
            .estimate
            .purchase_total_cents
            .is_some()
    );
    let mut p = s.project().clone();
    missing_case(&mut p);
    apply(&mut s, p);
    let r = s.report_source();
    let ds = diagnostics(&r);
    assert_eq!(ds.len(), 1);
    assert_eq!(
        ds[0].problem,
        PlywoodBuyingProblem::MissingVariant {
            family_id: "walnut".into(),
            role: MaterialRole::Case,
            nominal_thickness: Some(l("3/4")),
        }
    );
    assert_contributors(&r, &ds[0]);
    let rows = affected_rows(&ds[0]);
    // An open upper has two sides, one top and one bottom. Back width/height
    // depend on case thickness and must remain held even with a resolved back.
    let cases = case_rows(&r);
    assert_eq!(cases.values().sum::<u32>(), 4);
    for (id, qty) in cases {
        assert_eq!(rows.get(&id), Some(&qty));
    }
    let back = r
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "affected" && p.role == "case-back")
        .unwrap();
    assert_eq!(back.material_id, "walnut-back");
    assert_eq!(rows.get(&back.id), Some(&1));
    assert_held(&r, &rows);
    assert!(ds[0].affected.iter().all(|a| a.owner_id == "affected"));

    // Free-form metadata cannot be replaced with an actual-thickness guess.
    let mut p = fixture();
    let mut profile = p.profiles[0].clone();
    let mut fallback = p.material("ply34").unwrap().clone();
    fallback.id = "unknown-nominal".into();
    fallback.nominal = "supplier did not specify".into();
    profile.case_material = fallback.id.clone();
    p.materials.push(fallback);
    p.cabinet_mut("affected").unwrap().profile_override = Some(profile);
    let unknown = Session::new(p).report_source();
    assert!(diagnostics(&unknown).iter().any(|d| d.problem
        == PlywoodBuyingProblem::MissingVariant {
            family_id: "walnut".into(),
            role: MaterialRole::Case,
            nominal_thickness: None,
        }));
}

#[test]
fn missing_offer_preserves_demand_without_misclassifying_fit_or_exhaustion() {
    let mut p = fixture();
    no_offer(&mut p);
    let r = Session::new(p).report_source();
    let ds = diagnostics(&r);
    assert_eq!(ds.len(), 1);
    assert_eq!(
        ds[0].problem,
        PlywoodBuyingProblem::MissingSheetOffer {
            material_id: "walnut-case".into(),
            thickness: l("23/32"),
        }
    );
    assert_contributors(&r, &ds[0]);
    assert_eq!(affected_rows(&ds[0]), material_rows(&r));
    assert_eq!(material_rows(&r).values().sum::<u32>(), 6);
    assert_eq!(case_rows(&r).values().sum::<u32>(), 4);
    assert_held(&r, &material_rows(&r));
    // A matching product still exists in these two cases. Cutting, not report
    // string matching, distinguishes stock capacity and blank fit from setup.
    for exhausted in [false, true] {
        let mut p = fixture();
        let offer = p
            .stocks
            .iter_mut()
            .find(|s| s.id == "stock-walnut-case")
            .unwrap();
        if exhausted {
            offer.available = Some(0);
        } else {
            offer.width = l("1");
            offer.length = l("1");
        }
        let r = Session::new(p).report_source();
        assert_held(&r, &material_rows(&r));
        assert!(
            !diagnostics(&r)
                .iter()
                .any(|d| matches!(d.problem, PlywoodBuyingProblem::MissingSheetOffer { .. }))
        );
    }
}

#[test]
fn unknown_price_keeps_feasible_sheet_quantity_and_known_subtotal() {
    let known = Session::new(fixture()).report_source();
    // Four distinct sheet products (4 * 1000), one 6 x 96 x 1 rough board
    // (4 BF * 1000), and eight confirmed mounting fasteners (8 * 100).
    assert_eq!(
        known.calculations().unwrap().estimate.purchase_total_cents,
        Some(8800)
    );
    let mut p = fixture();
    price(&mut p, None);
    let r = Session::new(p).report_source();
    let ds = diagnostics(&r);
    assert_eq!(ds.len(), 1);
    assert_eq!(
        ds[0].problem,
        PlywoodBuyingProblem::PriceNeeded {
            stock_id: "stock-walnut-case".into()
        }
    );
    assert_contributors(&r, &ds[0]);
    assert_eq!(affected_rows(&ds[0]), material_rows(&r));
    assert_eq!(material_rows(&r).values().sum::<u32>(), 6);
    let c = r.calculations().unwrap();
    assert!(c.cuts.exclusions.is_empty());
    let line = c
        .estimate
        .lines
        .iter()
        .find(|l| l.id == "stock-walnut-case")
        .unwrap();
    // Depth behind the 3/4 frame: 12 - 3/4 = 11 1/4. Width between
    // 23/32 sides: 30 - 2*(23/32) = 28 9/16. Two 11 1/4 x 36
    // sides, two 28 9/16 x 11 1/4 panels and two 28 9/16 x 3 1/2
    // mounting rails fit one 48 x 96 sheet, allowing trim and kerf.
    let bottom = r
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "affected" && p.role == "case-bottom")
        .unwrap();
    assert_eq!(
        (bottom.width, bottom.length, bottom.thickness),
        (l("28 9/16"), l("11 1/4"), l("23/32"))
    );
    assert_eq!(
        (line.required, line.purchase_quantity, line.billed_quantity),
        (1., 1, 1.)
    );
    assert_eq!(line.unit_price_cents, None);
    assert_eq!(line.purchase_cost_cents, None);
    assert_eq!(c.estimate.purchase_total_cents, None);
    assert_eq!(c.estimate.known_purchase_cents, 7800);
    assert_eq!(
        c.estimate.known_purchase_cents,
        known.calculations().unwrap().estimate.known_purchase_cents - 1000
    );
    assert_eq!(
        c.cuts
            .sheets
            .iter()
            .filter(|s| s.material_id == "walnut-case")
            .count(),
        1
    );
}

#[test]
fn zero_price_repairs_cost_without_rewriting_captured_unknown_source() {
    let mut p = fixture();
    price(&mut p, None);
    let mut s = Session::new(p);
    let old = s.report_source();
    assert!(!old.calculations_ready());
    let mut p = s.project().clone();
    price(&mut p, Some(0));
    apply(&mut s, p);
    let new = s.report_source();
    assert_ne!(old.key(), new.key());
    assert!(diagnostics(&new).is_empty());
    let c = new.calculations().unwrap();
    let line = c
        .estimate
        .lines
        .iter()
        .find(|l| l.id == "stock-walnut-case")
        .unwrap();
    assert_eq!((line.required, line.purchase_quantity), (1., 1));
    assert_eq!(line.unit_price_cents, Some(0));
    assert_eq!(line.purchase_cost_cents, Some(0));
    assert_eq!(
        c.estimate.purchase_total_cents,
        Some(c.estimate.known_purchase_cents)
    );
    assert_eq!(c.estimate.purchase_total_cents, Some(7800));
    assert!(c.estimate.missing_prices.is_empty());
    // Evaluate the old cold source only after repair: lazy work must stay old.
    let old_ds = diagnostics(&old);
    assert_eq!(old_ds.len(), 1);
    assert_eq!(
        old_ds[0].problem,
        PlywoodBuyingProblem::PriceNeeded {
            stock_id: "stock-walnut-case".into()
        }
    );
    assert_eq!(
        old.calculations().unwrap().estimate.purchase_total_cents,
        None
    );
    assert!(std::ptr::eq(
        old.calculations().unwrap(),
        old.clone().calculations().unwrap()
    ));
    assert_eq!(
        old.calculations().unwrap().estimate.known_purchase_cents,
        c.estimate.known_purchase_cents
    );
}

#[test]
fn unrelated_scopes_remain_complete_for_each_setup_problem() {
    for failure in [0, 1, 2] {
        let mut p = fixture();
        match failure {
            0 => missing_case(&mut p),
            1 => no_offer(&mut p),
            _ => price(&mut p, None),
        }
        let whole = Session::new(p).report_source();
        let calc = whole.calculations().unwrap();
        assert_eq!(calc.estimate.purchase_total_cents, None);
        let sound_cost = calc
            .estimate
            .scopes
            .iter()
            .find(|s| s.scope == "cabinet" && s.id == "sound")
            .unwrap();
        assert!(sound_cost.known_purchase_cents > 0);
        assert_eq!(
            sound_cost.purchase_total_cents,
            Some(sound_cost.known_purchase_cents),
            "failure state {failure} poisoned unrelated allocation"
        );
        for basis in [
            PurchaseBasis::IndependentScope,
            PurchaseBasis::CombinedAllocation,
        ] {
            let sound = whole
                .with_scope("cabinet", "sound", "Sound", basis)
                .unwrap();
            assert!(diagnostics(&sound).is_empty());
            let affected = whole
                .with_scope("cabinet", "affected", "Affected", basis)
                .unwrap();
            let ds = diagnostics(&affected);
            assert!(!ds.is_empty());
            assert!(
                ds.iter()
                    .flat_map(|d| &d.affected)
                    .all(|a| a.cabinet_id == "affected")
            );
            if basis == PurchaseBasis::IndependentScope {
                let lines = &sound.calculations().unwrap().estimate.lines;
                assert_eq!(
                    lines
                        .iter()
                        .find(|l| l.id == "stock-ply34")
                        .unwrap()
                        .purchase_quantity,
                    1
                );
                assert!(sound.design().parts.iter().all(|p| p.cabinet_id == "sound"));
                assert!(
                    sound
                        .calculations()
                        .unwrap()
                        .estimate
                        .purchase_total_cents
                        .is_some()
                );
                assert_eq!(
                    affected
                        .calculations()
                        .unwrap()
                        .estimate
                        .purchase_total_cents,
                    None
                );
            } else {
                assert!(std::ptr::eq(sound.calculations().unwrap(), calc));
                assert_eq!(
                    sawdraft::purchasing::allocated_cost(
                        sound.project(),
                        &calc.estimate,
                        "cabinet",
                        "sound"
                    )
                    .unwrap(),
                    sound_cost.purchase_total_cents
                );
            }
        }
    }
}

#[path = "support/type_plywood.rs"]
mod type_plywood;
#[test]
fn linked_owner_diagnostics_keep_component_ids_and_survive_variant_repair() {
    let f = type_plywood::fixture();
    let mut p = f.project;
    p.cabinet_mut(&f.floor).unwrap().plywood_general_id = Some("walnut".into());
    p.plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .variants
        .retain(|v| v.nominal_thickness != l("3/4"));
    for offer in &mut p.stocks {
        offer.price_cents = Some(1000);
    }
    for h in &mut p.hardware {
        h.price_cents = Some(100);
    }
    let mut s = Session::new(p);
    let old = s.report_source();
    let members = type_plywood::modules(s.project(), &f.floor);
    assert_eq!(members.len(), 2);
    let mut repaired = s.project().clone();
    repaired
        .plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .variants
        .push(PlywoodVariant {
            nominal_thickness: l("3/4"),
            material_id: "walnut-34".into(),
        });
    apply(&mut s, repaired);
    let new = s.report_source();
    assert!(
        !diagnostics(&new)
            .iter()
            .any(|d| matches!(d.problem, PlywoodBuyingProblem::MissingVariant { .. }))
    );
    let ds = diagnostics(&old);
    let missing: Vec<_> = ds.iter().filter(|d| matches!(&d.problem, PlywoodBuyingProblem::MissingVariant { family_id, .. } if family_id == "walnut")).collect();
    assert!(!missing.is_empty());
    for d in &missing {
        assert_contributors(&old, d);
    }
    for member in members {
        assert!(
            missing
                .iter()
                .flat_map(|d| &d.affected)
                .any(|a| a.cabinet_id == member && a.owner_id == f.floor && a.role == "case-side")
        );
    }
    assert!(
        missing
            .iter()
            .flat_map(|d| &d.affected)
            .all(|a| a.owner_id == f.floor)
    );
    for d in missing {
        assert_held(&old, &affected_rows(d));
    }
}
