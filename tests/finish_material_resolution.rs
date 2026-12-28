//! Issue #78: resolve selections before the later physical-covering tickets.
//!
//! Expected interface additions:
//! * MaterialRole::Finish participates in EffectiveConstruction's existing
//!   material/source/family/nominal/thickness queries, independently of Case.
//! * ReportSource::finish_material_problems(cabinet_id: &str)
//!   -> Result<Vec<PlywoodBuyingProblem>, String> reports selection setup using
//!   the existing typed repair keys. It does not invent Parts or sheet demand.
//!   MissingVariant uses MaterialRole::Finish; a resolved selection with no
//!   compatible offer uses MissingSheetOffer; unknown offer prices use
//!   PriceNeeded. Explicit zero is a known price. These are captured-source
//!   queries, including while finish fabrication is disabled.
use sawdraft::{
    application::{PlywoodBuyingProblem, ReportSource, Session},
    construction::{EffectiveConstruction, MaterialRole, PlywoodSource},
    defaults,
    measure::Length,
    model::*,
};

fn fixture() -> Project {
    let mut p = defaults::empty_project();
    p.rooms[0].width = l("240");
    let mut run = Run::new("Finish selection", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("a", "12"), ("b", "60")] {
        let mut cabinet = Cabinet::preset(CabinetKind::Upper, id);
        cabinet.id = id.into();
        cabinet.offset = l(offset);
        cabinet.width = l("30");
        cabinet.mounting_fasteners = Some(4);
        cabinet.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(cabinet);
    }
    p.rooms[0].runs = vec![run];
    // Distinct physical products deliberately have identical display names.
    // Resolution must use references and nominal keys, never name heuristics.
    for (family, products) in [
        (
            "birch",
            vec![
                ("3/4", "birch-case", l("23/32")),
                ("1/4", "birch-thin", l("1/4")),
            ],
        ),
        ("walnut-finish", vec![("1/4", "finish-inch", l("1/4"))]),
        (
            "metric-finish",
            vec![("1/4", "finish-metric", Length::mm(6, 1))],
        ),
    ] {
        let mut variants = vec![];
        for (nominal, id, actual) in products {
            let mut material = p.material("walnut-ply14").unwrap().clone();
            material.id = id.into();
            material.name = "Physical plywood product".into();
            material.nominal = nominal.into();
            material.thickness = actual;
            material.rough_thickness = actual;
            p.materials.push(material);
            let mut stock = p
                .stocks
                .iter()
                .find(|s| s.material_id == "walnut-ply14")
                .unwrap()
                .clone();
            stock.id = format!("offer-{id}");
            stock.material_id = id.into();
            stock.price_cents = Some(4200);
            // No supplier/source is inferred by the application.
            stock.supplier.clear();
            stock.source.clear();
            p.stocks.push(stock);
            variants.push(PlywoodVariant {
                nominal_thickness: l(nominal),
                material_id: id.into(),
            });
        }
        p.plywood_families.push(PlywoodFamily {
            id: family.into(),
            name: family.into(),
            variants,
            appearance: None,
        });
    }
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("birch".into()),
        ..Default::default()
    });
    p
}

fn settings(choice: PlywoodChoice) -> FinishPanelSettings {
    FinishPanelSettings {
        enabled: false,
        material: choice,
        trim_allowance: l("1/8"),
    }
}

fn family(id: &str) -> PlywoodChoice {
    PlywoodChoice::FamilyId(id.into())
}

fn accept(session: &mut Session, next: Project) {
    let before = session.project().clone();
    let preview = session.preview_project(next);
    assert_eq!(
        session.project(),
        &before,
        "preview changed accepted selections"
    );
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    session.apply(preview).unwrap();
}

fn view<'a>(source: &'a ReportSource, id: &str) -> EffectiveConstruction<'a> {
    let p = source.project();
    p.construction(p.cabinet(id).unwrap().2).unwrap()
}

fn assert_finish(
    source: &ReportSource,
    id: &str,
    material: &str,
    origin: PlywoodSource,
    actual: Length,
) {
    let v = view(source, id);
    assert_eq!(v.material(MaterialRole::Finish).unwrap().id, material);
    assert_eq!(v.material_source(MaterialRole::Finish), origin);
    assert_eq!(v.nominal_thickness(MaterialRole::Finish), Some(l("1/4")));
    assert_eq!(v.thickness(MaterialRole::Finish).actual, Some(actual));
    assert_eq!(v.material(MaterialRole::Case).unwrap().id, "birch-case");
    assert_eq!(v.material(MaterialRole::Frame).unwrap().id, "walnut34");
}

#[test]
fn default_finish_is_quarter_walnut_independent_of_birch_case() {
    let p = fixture();
    let materials = p.materials.clone();
    let stocks = p.stocks.clone();
    let mut s = Session::new(p);
    // Exercise the same accepted-candidate seam as project settings.
    let mut next = s.project().clone();
    next.name = "Default finish requirement".into();
    accept(&mut s, next);
    let r = s.report_source();
    assert!(
        r.project().finish_panels.is_none(),
        "resolution must not opt in a legacy project"
    );
    assert_finish(
        &r,
        "a",
        "walnut-ply14",
        PlywoodSource::Construction,
        l("1/4"),
    );
    assert_eq!(
        r.project().materials,
        materials,
        "do not seed another finish catalog"
    );
    assert_eq!(r.project().stocks, stocks, "do not invent offers or prices");
    assert!(
        !r.calculations_ready(),
        "construction queries must remain cheap"
    );
}

#[test]
fn exception_use_default_history_and_owned_reopen_preserve_inheritance() {
    let mut s = Session::new(fixture());
    let mut next = s.project().clone();
    next.finish_panels = Some(settings(family("walnut-finish")));
    next.cabinet_mut("b").unwrap().finish_panels = Some(CabinetFinishPanels {
        material: Some(family("metric-finish")),
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            ..Default::default()
        },
        ..Default::default()
    });
    accept(&mut s, next);
    let exception = s.report_source();
    assert_finish(
        &exception,
        "a",
        "finish-inch",
        PlywoodSource::Project,
        l("1/4"),
    );
    assert_finish(
        &exception,
        "b",
        "finish-metric",
        PlywoodSource::Cabinet,
        Length::mm(6, 1),
    );
    let mut next = s.project().clone();
    // "Use default" removes only the material pin, preserving face intent.
    next.cabinet_mut("b")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .material = None;
    accept(&mut s, next);
    assert_finish(
        &s.report_source(),
        "b",
        "finish-inch",
        PlywoodSource::Project,
        l("1/4"),
    );
    assert!(s.undo());
    assert_finish(
        &s.report_source(),
        "b",
        "finish-metric",
        PlywoodSource::Cabinet,
        Length::mm(6, 1),
    );
    assert!(s.redo());
    let path =
        std::env::temp_dir().join(format!("finish-resolution-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    drop(s);
    let mut reopened = Session::open_owned(&path).unwrap();
    let local = reopened
        .project()
        .cabinet("b")
        .unwrap()
        .2
        .finish_panels
        .as_ref()
        .unwrap();
    assert!(local.material.is_none());
    assert_eq!(local.faces.left, FinishFaceMode::LeaveUncovered);
    assert_finish(
        &reopened.report_source(),
        "b",
        "finish-inch",
        PlywoodSource::Project,
        l("1/4"),
    );
    let mut next = reopened.project().clone();
    next.finish_panels.as_mut().unwrap().material = family("metric-finish");
    accept(&mut reopened, next);
    for id in ["a", "b"] {
        assert_finish(
            &reopened.report_source(),
            id,
            "finish-metric",
            PlywoodSource::Project,
            Length::mm(6, 1),
        );
    }
    // A held report source retains the original exception and project choice.
    assert_finish(
        &exception,
        "a",
        "finish-inch",
        PlywoodSource::Project,
        l("1/4"),
    );
    assert_finish(
        &exception,
        "b",
        "finish-metric",
        PlywoodSource::Cabinet,
        Length::mm(6, 1),
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn nominal_quarter_variants_keep_exact_actual_values_and_other_selections() {
    let mut s = Session::new(fixture());
    let before = s.report_source();
    for (choice, material, actual, expected_family) in [
        (
            family("walnut-finish"),
            "finish-inch",
            l("1/4"),
            Some("walnut-finish"),
        ),
        (
            family("metric-finish"),
            "finish-metric",
            Length::mm(6, 1),
            Some("metric-finish"),
        ),
        (
            PlywoodChoice::MaterialId("finish-inch".into()),
            "finish-inch",
            l("1/4"),
            None,
        ),
    ] {
        let mut next = s.project().clone();
        next.finish_panels = Some(settings(choice));
        accept(&mut s, next);
        let r = s.report_source();
        assert_finish(&r, "a", material, PlywoodSource::Project, actual);
        assert_eq!(
            view(&r, "a").family_id(MaterialRole::Finish),
            expected_family
        );
        // Exact units: 6 mm = 30/127 inch, not 1/4 inch or 7/32 inch.
        if material == "finish-metric" {
            assert_eq!(
                view(&r, "a").thickness(MaterialRole::Finish).actual,
                Some(Length::inch(30, 127))
            );
            assert_ne!(actual, l("1/4"));
        }
        for id in ["a", "b"] {
            for role in EffectiveConstruction::PLYWOOD_ROLES
                .into_iter()
                .chain([MaterialRole::Frame])
            {
                if role == MaterialRole::Finish {
                    continue;
                }
                assert_eq!(
                    view(&r, id).material_id(role),
                    view(&before, id).material_id(role),
                    "finish edit changed {id}/{role:?}"
                );
                assert_eq!(
                    view(&r, id).material_source(role),
                    view(&before, id).material_source(role)
                );
            }
            let old = before.project().cabinet(id).unwrap().2;
            let new = r.project().cabinet(id).unwrap().2;
            assert_eq!(new.plywood_general_id, old.plywood_general_id);
            assert_eq!(new.plywood_context, old.plywood_context);
            assert_eq!(new.profile_id, old.profile_id);
        }
        assert_eq!(r.project().profiles, before.project().profiles);
        assert_eq!(r.project().materials, before.project().materials);
        assert_eq!(r.project().stocks, before.project().stocks);
        assert_eq!(
            r.project().hardwood_purchasing,
            before.project().hardwood_purchasing
        );
    }
}

#[test]
fn missing_nominal_variant_is_actionable_and_never_uses_case_stock() {
    let mut s = Session::new(fixture());
    let mut next = s.project().clone();
    next.finish_panels = Some(settings(family("walnut-finish")));
    // An existing family and a physically available 1/4 product are insufficient
    // when the selected family's nominal 1/4 mapping is absent.
    let f = next
        .plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut-finish")
        .unwrap();
    f.variants[0].nominal_thickness = l("3/4");
    accept(&mut s, next);
    let unresolved = s.report_source();
    let v = view(&unresolved, "a");
    assert!(v.material(MaterialRole::Finish).is_none());
    assert_eq!(v.thickness(MaterialRole::Finish).actual, None);
    assert_eq!(v.family_id(MaterialRole::Finish), Some("walnut-finish"));
    assert_eq!(
        v.material_source(MaterialRole::Finish),
        PlywoodSource::Project
    );
    assert_eq!(v.material(MaterialRole::Case).unwrap().id, "birch-case");
    let expected = vec![PlywoodBuyingProblem::MissingVariant {
        family_id: "walnut-finish".into(),
        role: MaterialRole::Finish,
        nominal_thickness: Some(l("1/4")),
    }];
    assert_eq!(unresolved.finish_material_problems("a").unwrap(), expected);
    let mut next = s.project().clone();
    next.plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut-finish")
        .unwrap()
        .variants[0]
        .nominal_thickness = l("1/4");
    accept(&mut s, next);
    assert_finish(
        &s.report_source(),
        "a",
        "finish-inch",
        PlywoodSource::Project,
        l("1/4"),
    );
    assert!(
        s.report_source()
            .finish_material_problems("a")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        unresolved.finish_material_problems("a").unwrap(),
        expected,
        "lazy old report must retain unresolved selection"
    );
    // An unresolved cabinet exception also wins over a fully usable project
    // selection; falling back to that project's stock would hide the problem.
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().material = family("metric-finish");
    next.cabinet_mut("b").unwrap().finish_panels = Some(CabinetFinishPanels {
        material: Some(family("walnut-finish")),
        ..Default::default()
    });
    next.plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut-finish")
        .unwrap()
        .variants[0]
        .nominal_thickness = l("3/4");
    accept(&mut s, next);
    let r = s.report_source();
    assert_finish(
        &r,
        "a",
        "finish-metric",
        PlywoodSource::Project,
        Length::mm(6, 1),
    );
    assert!(view(&r, "b").material(MaterialRole::Finish).is_none());
    assert_eq!(
        view(&r, "b").material_source(MaterialRole::Finish),
        PlywoodSource::Cabinet
    );
    assert_eq!(r.finish_material_problems("b").unwrap(), expected);
}

#[test]
fn missing_offer_unknown_price_and_known_zero_remain_distinct_in_captured_reports() {
    let mut s = Session::new(fixture());
    let mut next = s.project().clone();
    next.finish_panels = Some(settings(family("metric-finish")));
    let offer = next
        .stocks
        .iter()
        .find(|s| s.id == "offer-finish-metric")
        .unwrap()
        .clone();
    next.stocks.retain(|s| s.id != offer.id);
    accept(&mut s, next);
    let no_offer = s.report_source();
    assert_finish(
        &no_offer,
        "a",
        "finish-metric",
        PlywoodSource::Project,
        Length::mm(6, 1),
    );
    let missing_offer = vec![PlywoodBuyingProblem::MissingSheetOffer {
        material_id: "finish-metric".into(),
        thickness: Length::mm(6, 1),
    }];
    assert_eq!(
        no_offer.finish_material_problems("a").unwrap(),
        missing_offer
    );
    // Available birch and 1/4-inch walnut offers must not repair 6-mm stock.
    assert!(
        !no_offer
            .project()
            .stocks
            .iter()
            .any(|s| s.material_id == "finish-metric")
    );
    let mut next = s.project().clone();
    let mut unknown = offer.clone();
    unknown.price_cents = None;
    next.stocks.push(unknown);
    accept(&mut s, next);
    let unknown_price = s.report_source();
    let price_needed = vec![PlywoodBuyingProblem::PriceNeeded {
        stock_id: offer.id.clone(),
    }];
    assert_eq!(
        unknown_price.finish_material_problems("a").unwrap(),
        price_needed
    );
    for price in [Some(0), Some(4200)] {
        let mut next = s.project().clone();
        next.stocks
            .iter_mut()
            .find(|s| s.id == offer.id)
            .unwrap()
            .price_cents = price;
        accept(&mut s, next);
        let r = s.report_source();
        assert!(r.finish_material_problems("a").unwrap().is_empty());
        let selected = r
            .project()
            .stocks
            .iter()
            .find(|s| s.id == offer.id)
            .unwrap();
        assert_eq!(selected.price_cents, price);
        assert!(selected.supplier.is_empty());
        assert!(selected.source.is_empty());
        assert_finish(
            &r,
            "a",
            "finish-metric",
            PlywoodSource::Project,
            Length::mm(6, 1),
        );
    }
    assert_eq!(
        no_offer.finish_material_problems("a").unwrap(),
        missing_offer
    );
    assert_eq!(
        unknown_price.finish_material_problems("a").unwrap(),
        price_needed
    );
}
