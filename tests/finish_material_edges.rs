use sawdraft::{
    application::{PlywoodBuyingProblem, PurchaseBasis, Session},
    construction::{MaterialRole, PlywoodSource},
    defaults,
    model::*,
    persistence,
};
#[path = "support/type_plywood.rs"]
mod type_plywood;

#[test]
fn finish_is_query_only_and_cannot_be_serialized_as_a_plywood_role() {
    assert!(serde_json::to_value(MaterialRole::Finish).is_err());
    assert!(serde_json::from_str::<MaterialRole>("\"finish\"").is_err());
    // Existing persisted construction roles retain their spelling and roundtrip.
    assert_eq!(
        serde_json::to_value(MaterialRole::Case).unwrap(),
        serde_json::json!("case")
    );
    assert_eq!(
        serde_json::from_str::<MaterialRole>("\"case\"").unwrap(),
        MaterialRole::Case
    );
}

#[test]
fn finish_role_intent_is_rejected_atomically_and_accepted_project_stays_saveable() {
    let fixture = type_plywood::fixture();
    let mut session = Session::new(fixture.project);
    let before = session.project().clone();
    let held = session.report_source();
    let path = std::env::temp_dir().join(format!("finish-role-{}.json", uuid::Uuid::new_v4()));
    for family in [Some("walnut"), None] {
        let error = session
            .preview_cabinet_plywood_role(&fixture.floor, MaterialRole::Finish, family)
            .expect_err("Finish is not an editable construction role");
        assert!(error.contains("finish_panels"), "{error}");
    }
    for location in ["project", "type", "cabinet"] {
        let mut invalid = before.clone();
        match location {
            "project" => {
                invalid
                    .plywood_defaults
                    .get_or_insert_default()
                    .roles
                    .insert(MaterialRole::Finish, "walnut".into());
            }
            "type" => {
                invalid
                    .plywood_type_defaults
                    .entry(PlywoodCabinetType::Base)
                    .or_default()
                    .roles
                    .insert(MaterialRole::Finish, "walnut".into());
            }
            "cabinet" => {
                invalid
                    .cabinet_mut(&fixture.floor)
                    .unwrap()
                    .plywood_context
                    .insert(
                        MaterialRole::Finish,
                        PlywoodChoice::FamilyId("walnut".into()),
                    );
            }
            _ => unreachable!(),
        }
        let error = persistence::validate_references(&invalid).unwrap_err();
        assert!(error.contains("finish_panels"), "{location}: {error}");
        let preview = session.preview_project(invalid);
        assert!(session.apply(preview).is_err(), "{location}");
        assert_eq!(session.project(), &before, "{location}");
        assert_eq!(held.project(), &before);
        assert!(!session.can_undo());
        persistence::save_project(session.project(), &path).unwrap();
        assert_eq!(persistence::load_project(&path).unwrap(), before);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn absent_default_product_stays_unresolved_without_catalog_or_demand_changes() {
    let mut project = defaults::legacy_project();
    let mut run = Run::new("Legacy", RunKind::Wall);
    let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Legacy");
    cabinet.id = "legacy".into();
    run.cabinets.push(cabinet);
    project.rooms[0].runs.push(run);
    let session = Session::new(project);
    let report = session.report_source();
    let before = report.project().clone();
    let view = before
        .construction(before.cabinet("legacy").unwrap().2)
        .unwrap();
    assert!(view.material(MaterialRole::Finish).is_none());
    assert_eq!(view.nominal_thickness(MaterialRole::Finish), Some(l("1/4")));
    assert_eq!(
        view.material_source(MaterialRole::Finish),
        PlywoodSource::Construction
    );
    assert_eq!(
        report.finish_material_problems("legacy").unwrap(),
        vec![PlywoodBuyingProblem::MissingVariant {
            family_id: "walnut-ply14".into(),
            role: MaterialRole::Finish,
            nominal_thickness: Some(l("1/4")),
        }]
    );
    assert!(!report.calculations_ready());
    assert_eq!(report.project(), &before);
    assert!(
        report
            .design()
            .parts
            .iter()
            .all(|part| !part.role.contains("finish"))
    );
    assert!(report.finish_material_problems("unknown").is_err());
}

#[test]
fn selection_setup_reuses_sheet_and_offcut_compatibility_without_cutting() {
    let fixture = type_plywood::fixture();
    let mut session = Session::new(fixture.project);
    let mut next = session.project().clone();
    next.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::FamilyId("walnut".into()),
        trim_allowance: l("1/8"),
    });
    let mut offer = next
        .stocks
        .iter()
        .find(|s| s.material_id == "walnut-14")
        .unwrap()
        .clone();
    next.stocks.retain(|s| s.material_id != "walnut-14");
    offer.kind = StockKind::Board;
    offer.price_cents = Some(0);
    next.stocks.push(offer.clone());
    for (kind, use_offcuts, missing) in [
        (StockKind::Board, true, true),
        (StockKind::Offcut, false, true),
        (StockKind::Offcut, true, false),
    ] {
        next.stocks
            .iter_mut()
            .find(|s| s.id == offer.id)
            .unwrap()
            .kind = kind;
        next.cutting.use_offcuts = use_offcuts;
        let preview = session.preview_project(next);
        assert!(preview.blocking_errors().is_empty());
        session.apply(preview).unwrap();
        let report = session.report_source();
        let problems = report.finish_material_problems(&fixture.floor).unwrap();
        if missing {
            assert_eq!(
                problems,
                vec![PlywoodBuyingProblem::MissingSheetOffer {
                    material_id: "walnut-14".into(),
                    thickness: l("1/4"),
                }]
            );
        } else {
            assert!(problems.is_empty());
        }
        assert!(!report.calculations_ready());
        next = session.project().clone();
    }
}

#[test]
fn independent_component_scope_keeps_owner_choice_and_member_pin_precedence() {
    let fixture = type_plywood::fixture();
    let mut session = Session::new(fixture.project);
    let mut next = session.project().clone();
    next.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::FamilyId("birch".into()),
        trim_allowance: l("1/8"),
    });
    next.cabinet_mut(&fixture.floor).unwrap().finish_panels = Some(CabinetFinishPanels {
        material: Some(PlywoodChoice::FamilyId("walnut".into())),
        ..Default::default()
    });
    // Make the owner's missing offer observable even when scoped to a member.
    next.stocks.retain(|stock| stock.material_id != "walnut-14");
    let members = type_plywood::modules(&next, &fixture.floor);
    let member = members.iter().find(|id| **id != fixture.floor).unwrap();
    let preview = session.preview_project(next);
    assert!(preview.blocking_errors().is_empty());
    session.apply(preview).unwrap();
    let held = session.report_source();
    for basis in [
        PurchaseBasis::IndependentScope,
        PurchaseBasis::CombinedAllocation,
    ] {
        let scoped = held.with_scope("cabinet", member, "Member", basis).unwrap();
        assert_eq!(
            scoped.finish_material_problems(member).unwrap(),
            vec![PlywoodBuyingProblem::MissingSheetOffer {
                material_id: "walnut-14".into(),
                thickness: l("1/4")
            }]
        );
        assert!(scoped.finish_material_problems("support").is_err());
        assert!(!scoped.calculations_ready());
    }
    let project = held.project();
    let support = project
        .construction(project.cabinet("support").unwrap().2)
        .unwrap();
    assert_eq!(support.material_id(MaterialRole::Finish), "birch-14");
    assert_eq!(
        support.material_source(MaterialRole::Finish),
        PlywoodSource::Project
    );

    let mut next = session.project().clone();
    next.cabinet_mut(member).unwrap().finish_panels = Some(CabinetFinishPanels {
        material: Some(PlywoodChoice::FamilyId("maple".into())),
        ..Default::default()
    });
    let preview = session.preview_project(next);
    assert!(preview.blocking_errors().is_empty());
    session.apply(preview).unwrap();
    let report = session.report_source();
    let project = report.project();
    let view = project
        .construction(project.cabinet(member).unwrap().2)
        .unwrap();
    assert_eq!(view.material_id(MaterialRole::Finish), "maple-14");
    assert_eq!(
        view.material_source(MaterialRole::Finish),
        PlywoodSource::Cabinet
    );
    assert!(matches!(
        held.finish_material_problems(member).unwrap().as_slice(),
        [PlywoodBuyingProblem::MissingSheetOffer { .. }]
    ));
}
