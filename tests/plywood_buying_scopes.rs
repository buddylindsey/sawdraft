use sawdraft::{
    application::{PlywoodBuyingProblem, PurchaseBasis, Session},
    measure::Length,
    model::l,
};
#[path = "support/type_plywood.rs"]
mod type_plywood;

#[test]
fn independent_linked_component_keeps_original_owner_and_missing_requirement() {
    let fixture = type_plywood::fixture();
    let mut project = fixture.project;
    project
        .cabinet_mut(&fixture.floor)
        .unwrap()
        .plywood_general_id = Some("walnut".into());
    project
        .plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .variants
        .retain(|variant| variant.nominal_thickness != l("3/4"));
    let members = type_plywood::modules(&project, &fixture.floor);
    let whole = Session::new(project).report_source();
    for member in members {
        for basis in [
            PurchaseBasis::IndependentScope,
            PurchaseBasis::CombinedAllocation,
        ] {
            let scope = whole
                .with_scope("cabinet", &member, "Component", basis)
                .unwrap();
            let diagnostics = scope.plywood_buying_diagnostics().unwrap();
            let missing: Vec<_> = diagnostics.iter().filter(|d| matches!(
                &d.problem, PlywoodBuyingProblem::MissingVariant { family_id, .. } if family_id == "walnut"
            )).collect();
            assert!(!missing.is_empty());
            assert!(
                missing
                    .iter()
                    .flat_map(|d| &d.affected)
                    .all(|a| a.owner_id == fixture.floor && a.cabinet_id == member)
            );
            assert!(
                missing
                    .iter()
                    .flat_map(|d| &d.affected)
                    .any(|a| a.role == "case-side")
            );
        }
    }
}

#[test]
fn unresolved_front_fixings_only_invalidate_the_owning_cabinet_run_and_room() {
    use sawdraft::{defaults, measure::Length, model::*, purchasing};

    let mut project = defaults::empty_project();
    let mut run = Run::new("Drawer run", RunKind::Wall);
    run.id = "affected-run".into();
    run.fitting_allowance = Length::ZERO;
    let mut drawer = Cabinet::preset(CabinetKind::Base, "Drawer");
    drawer.id = "affected".into();
    drawer.width = l("36");
    drawer.mounting_fasteners = Some(4);
    drawer.pull_id = Some(String::new());
    run.cabinets.push(drawer);
    project.rooms[0].id = "affected-room".into();
    project.rooms[0].runs = vec![run];

    let mut sound_room = project.rooms[0].clone();
    sound_room.id = "sound-room".into();
    sound_room.runs[0].id = "sound-run".into();
    let mut sound = Cabinet::preset(CabinetKind::Upper, "Sound");
    sound.id = "sound".into();
    sound.width = l("30");
    sound.mounting_fasteners = Some(4);
    sound.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    sound_room.runs[0].cabinets = vec![sound];
    project.rooms.push(sound_room);
    for stock in &mut project.stocks {
        stock.price_cents = Some(1000);
    }
    for hardware in &mut project.hardware {
        hardware.price_cents = Some(100);
    }
    for offer in project.hardwood_purchasing.values_mut() {
        offer.mode = HardwoodMode::MeasuredBoards;
    }

    for side in [
        ClearanceSide::Front,
        ClearanceSide::Left,
        ClearanceSide::Right,
    ] {
        let mut record = OperatingClearance {
            id: new_id("clearance"),
            cabinet_id: "affected".into(),
            side,
            adjacent_object_id: None,
            reserved_width: Length::ZERO,
            required_gap: Length::ZERO,
            opening_degrees: Some(90),
            pull_projection: Length::ZERO,
            source: "Test fixture measured open site".into(),
            applicability: "Selected drawer and slide".into(),
            site_condition: "No adjacent obstructions".into(),
            verified_input_basis: None,
        };
        record.verified_input_basis =
            Some(sawdraft::clearance::verification_basis(&project, &record));
        project.operating_clearances.push(record);
    }
    let source = Session::new(project).report_source();
    let design = source.design();
    for field in ["front_attachment_prototype", "pull_bolts"] {
        assert!(design.issues.iter().any(|issue| {
            issue.field == field
                && source
                    .project()
                    .cabinet("affected")
                    .unwrap()
                    .2
                    .sections
                    .iter()
                    .any(|s| s.fronts.iter().any(|front| front.id == issue.entity_id))
        }));
    }
    // These unresolved fixings have neither blocked stock nor a hardware row;
    // completeness must therefore follow the front issue's actual owner.
    assert!(design.parts.iter().all(|part| part.ready));
    assert!(design.hardware.iter().all(|usage| usage.ready));
    assert!(
        design
            .issues
            .iter()
            .filter(|i| i.severity != Severity::Warning)
            .all(|i| {
                matches!(
                    i.field.as_str(),
                    "front_attachment_prototype" | "pull_bolts"
                )
            }),
        "{:?}",
        design.issues
    );
    let calculations = source.calculations().unwrap();
    assert!(calculations.cuts.exclusions.is_empty());
    assert!(
        calculations
            .estimate
            .lines
            .iter()
            .all(|line| line.purchase_cost_cents.is_some())
    );
    assert_eq!(calculations.estimate.purchase_total_cents, None);
    for (scope, affected, sound) in [
        ("cabinet", "affected", "sound"),
        ("run", "affected-run", "sound-run"),
        ("room", "affected-room", "sound-room"),
    ] {
        assert_eq!(
            purchasing::allocated_cost(source.project(), &calculations.estimate, scope, affected)
                .unwrap(),
            None
        );
        let sound_cost = calculations
            .estimate
            .scopes
            .iter()
            .find(|s| s.scope == scope && s.id == sound)
            .unwrap();
        assert!(sound_cost.known_purchase_cents > 0);
        assert_eq!(
            purchasing::allocated_cost(source.project(), &calculations.estimate, scope, sound)
                .unwrap(),
            Some(sound_cost.known_purchase_cents)
        );
    }
}

#[test]
fn explicit_platform_retains_its_own_missing_nominal_in_every_scope() {
    use sawdraft::{construction::MaterialRole, layout};
    for remove_case_too in [false, true] {
        let mut project = type_plywood::fixture().project;
        layout::materialize_platforms(&mut project);
        let mut profile = project.profiles[0].clone();
        profile.case_material = "mdf12".into();
        project.rooms[0].runs[0]
            .platform_spans
            .as_mut()
            .unwrap()
            .iter_mut()
            .find(|span| span.members == ["doors"])
            .unwrap()
            .profile_override = Some(profile);
        project.cabinet_mut("doors").unwrap().plywood_general_id = Some("walnut".into());
        project
            .plywood_families
            .iter_mut()
            .find(|f| f.id == "walnut")
            .unwrap()
            .variants
            .retain(|v| {
                v.nominal_thickness != l("1/2")
                    && (!remove_case_too || v.nominal_thickness != l("3/4"))
            });
        let mut session = Session::new(project);
        let source = session.report_source();
        assert!(!source.calculations_ready());
        let mut repaired = session.project().clone();
        repaired
            .plywood_families
            .iter_mut()
            .find(|f| f.id == "walnut")
            .unwrap()
            .variants = type_plywood::fixture()
            .project
            .plywood_families
            .into_iter()
            .find(|f| f.id == "walnut")
            .unwrap()
            .variants;
        let preview = session.preview_project(repaired);
        assert!(preview.blocking_errors().is_empty());
        session.apply(preview).unwrap();
        let fresh = session.report_source();
        for report in [
            fresh.clone(),
            fresh
                .with_scope("cabinet", "doors", "Doors", PurchaseBasis::IndependentScope)
                .unwrap(),
        ] {
            assert!(
                !report
                    .plywood_buying_diagnostics()
                    .unwrap()
                    .iter()
                    .any(|d| matches!(&d.problem,
                PlywoodBuyingProblem::MissingVariant { family_id, .. } if family_id == "walnut"))
            );
        }
        let platform_ids: std::collections::BTreeSet<_> = source
            .design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == "doors" && p.role == "platform")
            .map(|p| {
                assert!(!p.ready);
                p.id.clone()
            })
            .collect();
        assert!(!platform_ids.is_empty());
        let mut sources = vec![source.clone()];
        for basis in [
            PurchaseBasis::IndependentScope,
            PurchaseBasis::CombinedAllocation,
        ] {
            sources.push(
                source
                    .with_scope("cabinet", "doors", "Doors", basis)
                    .unwrap(),
            );
            sources.push(source.with_scope("run", "types", "Run", basis).unwrap());
        }
        for report in sources {
            let diagnostics = report.plywood_buying_diagnostics().unwrap();
            let platform = diagnostics
                .iter()
                .find(|d| {
                    d.problem
                        == PlywoodBuyingProblem::MissingVariant {
                            family_id: "walnut".into(),
                            role: MaterialRole::Case,
                            nominal_thickness: Some(l("1/2")),
                        }
                })
                .unwrap();
            assert_eq!(
                platform
                    .affected
                    .iter()
                    .map(|a| a.part_id.clone())
                    .collect::<std::collections::BTreeSet<_>>(),
                platform_ids
            );
            assert!(
                platform
                    .affected
                    .iter()
                    .all(|a| a.owner_id == "doors" && a.cabinet_id == "doors")
            );
            assert!(diagnostics.iter().filter(|d| matches!(d.problem, PlywoodBuyingProblem::MissingVariant { nominal_thickness: Some(t), .. } if t == l("3/4")))
                .flat_map(|d| &d.affected).all(|a| !platform_ids.contains(&a.part_id)));
        }
    }
}

fn ready_priced_scopes() -> sawdraft::model::Project {
    use sawdraft::{defaults, model::*};
    let mut project = defaults::legacy_project();
    project.rooms.clear();
    for id in ["affected", "sound"] {
        let mut room = Room::new(id);
        room.id = format!("{id}-room");
        let mut run = Run::new(id, RunKind::Wall);
        run.id = format!("{id}-run");
        run.length = l("180");
        run.fitting_allowance = Length::ZERO;
        let mut cabinet = Cabinet::preset(CabinetKind::Upper, id);
        cabinet.id = id.into();
        cabinet.width = l("30");
        cabinet.mounting_fasteners = Some(4);
        cabinet.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(cabinet);
        room.runs.push(run);
        project.rooms.push(room);
    }
    for s in &mut project.stocks {
        s.price_cents = Some(1000);
    }
    for h in &mut project.hardware {
        h.price_cents = Some(100);
    }
    for o in project.hardwood_purchasing.values_mut() {
        o.mode = HardwoodMode::MeasuredBoards;
    }
    project
}

#[test]
fn planning_crown_invalidates_only_its_cabinet_run_and_room() {
    use sawdraft::model::*;
    let mut project = ready_priced_scopes();
    project.cabinet_mut("affected").unwrap().crown =
        Some(CrownSpec::planning(CrownStyle::SquareStepped));
    assert_issue_scopes(project, "crown", true);
}

#[test]
fn unverified_appliance_without_upper_invalidates_its_run_and_room() {
    use sawdraft::model::*;
    let mut project = ready_priced_scopes();
    project.rooms[0].runs[0]
        .appliance_openings
        .push(ApplianceOpening {
            id: "opening".into(),
            name: "Fridge".into(),
            kind: ApplianceKind::Refrigerator,
            row: 0,
            offset: l("60"),
            width: l("36"),
            depth: l("24"),
            mount_height: Length::ZERO,
            height: l("70"),
            body_width: None,
            body_depth: None,
            body_height: None,
            clearance_left: None,
            clearance_right: None,
            clearance_top: None,
            clearance_back: None,
            model: String::new(),
            source: String::new(),
            clearances_verified: false,
            reserved_space: false,
            service_zones: vec![],
            door_swing_zones: vec![],
            enclosure_panels: vec![],
        });
    assert_issue_scopes(project, "appliance", false);
}

fn assert_issue_scopes(project: sawdraft::model::Project, field: &str, cabinet_incomplete: bool) {
    use sawdraft::model::Severity;
    let source = Session::new(project).report_source();
    assert!(source.design().parts.iter().all(|p| p.ready));
    assert!(source.design().hardware.iter().all(|h| h.ready));
    let issues: Vec<_> = source
        .design()
        .issues
        .iter()
        .filter(|i| i.severity != Severity::Warning)
        .collect();
    assert!(!issues.is_empty());
    assert!(issues.iter().all(|i| i.field == field), "{issues:?}");
    let calculation = source.calculations().unwrap();
    assert!(calculation.cuts.exclusions.is_empty());
    assert!(
        calculation
            .estimate
            .lines
            .iter()
            .all(|l| l.purchase_cost_cents.is_some())
    );
    assert_eq!(calculation.estimate.purchase_total_cents, None);
    for (scope, affected, sound) in [
        ("cabinet", "affected", "sound"),
        ("run", "affected-run", "sound-run"),
        ("room", "affected-room", "sound-room"),
    ] {
        for (id, incomplete) in [
            (affected, scope != "cabinet" || cabinet_incomplete),
            (sound, false),
        ] {
            let cost = calculation
                .estimate
                .scopes
                .iter()
                .find(|s| s.scope == scope && s.id == id)
                .unwrap();
            assert!(cost.known_purchase_cents > 0);
            assert_eq!(
                cost.purchase_total_cents,
                if incomplete {
                    None
                } else {
                    Some(cost.known_purchase_cents)
                },
                "{scope} {id}"
            );
            for basis in [
                PurchaseBasis::IndependentScope,
                PurchaseBasis::CombinedAllocation,
            ] {
                let report = source.with_scope(scope, id, id, basis).unwrap();
                let scoped = report.calculations().unwrap();
                let cost = scoped
                    .estimate
                    .scopes
                    .iter()
                    .find(|s| s.scope == scope && s.id == id)
                    .unwrap();
                assert_eq!(
                    cost.purchase_total_cents.is_none(),
                    incomplete,
                    "{scope} {id} {basis:?}"
                );
            }
        }
    }
}

#[test]
fn missing_base_case_does_not_invalidate_configured_neighbor() {
    use sawdraft::model::*;
    let catalog = type_plywood::fixture().project;
    let mut p = ready_priced_scopes();
    p.materials = catalog.materials;
    p.plywood_families = catalog.plywood_families;
    p.stocks = catalog.stocks;
    for stock in &mut p.stocks {
        stock.price_cents = Some(1000);
    }
    let mut sound = p.rooms.pop().unwrap().runs.remove(0).cabinets.remove(0);
    sound.offset = l("40");
    p.rooms[0].runs[0].cabinets.push(sound);
    for c in &mut p.rooms[0].runs[0].cabinets {
        c.kind = CabinetKind::Base;
    }
    p.cabinet_mut("affected").unwrap().plywood_general_id = Some("walnut".into());
    p.plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .variants
        .retain(|v| v.nominal_thickness != l("3/4"));
    let source = Session::new(p).report_source();
    assert!(
        source
            .design()
            .issues
            .iter()
            .any(|i| i.field == "platform.setback" && i.entity_id == "affected")
    );
    assert_eq!(
        source.calculations().unwrap().estimate.purchase_total_cents,
        None
    );
    for basis in [
        PurchaseBasis::IndependentScope,
        PurchaseBasis::CombinedAllocation,
    ] {
        let report = source
            .with_scope("cabinet", "sound", "Sound", basis)
            .unwrap();
        let calc = report.calculations().unwrap();
        let cost = calc
            .estimate
            .scopes
            .iter()
            .find(|s| s.id == "sound")
            .unwrap();
        assert!(cost.known_purchase_cents > 0);
        assert_eq!(
            cost.purchase_total_cents,
            Some(cost.known_purchase_cents),
            "{basis:?}"
        );
    }
}

#[test]
fn ambiguous_obstacle_invalidates_its_room_but_preserves_other_rooms() {
    use sawdraft::model::*;
    let mut p = ready_priced_scopes();
    let mut duplicate = p.rooms[0].runs[0].clone();
    duplicate.id = "ambiguous-wall".into();
    duplicate.cabinets.clear();
    p.rooms[0].runs.push(duplicate);
    p.rooms[0].obstacles.push(Obstacle {
        id: "unassigned-window".into(),
        name: "Window".into(),
        kind: ObstacleKind::Window,
        wall_face: None,
        x: l("90"),
        y: Length::ZERO,
        width: l("30"),
        depth: Length::ZERO,
        z: l("36"),
        height: l("30"),
        clearance: Length::ZERO,
    });
    assert_issue_scopes(p, "obstacles.owner", true);
}

#[test]
fn missing_machining_roles_name_dependent_parts_and_exact_quantities() {
    use sawdraft::{construction::MaterialRole, model::*};
    for (role, cabinet, nominal, dependent) in [
        (MaterialRole::Back, "upper", "1/4", "case-side"),
        (MaterialRole::DoorPanel, "doors", "1/4", "front-stile"),
        (MaterialRole::DrawerPanel, "drawers", "1/2", "front-rail"),
    ] {
        let mut p = type_plywood::fixture().project;
        p.cabinet_mut(cabinet).unwrap().plywood_general_id = Some("walnut".into());
        p.plywood_families
            .iter_mut()
            .find(|f| f.id == "walnut")
            .unwrap()
            .variants
            .retain(|v| v.nominal_thickness != l(nominal));
        let source = Session::new(p).report_source();
        let diagnostics = source.plywood_buying_diagnostics().unwrap();
        let diagnostic = diagnostics
            .iter()
            .find(|d| {
                d.problem
                    == PlywoodBuyingProblem::MissingVariant {
                        family_id: "walnut".into(),
                        role,
                        nominal_thickness: Some(l(nominal)),
                    }
            })
            .unwrap();
        let expected: Vec<_> = source
            .design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == cabinet && p.role == dependent)
            .collect();
        assert!(!expected.is_empty(), "{role:?}");
        for part in expected {
            assert!(!part.ready);
            assert!(part.machining.is_empty());
            let row = diagnostic
                .affected
                .iter()
                .find(|a| a.part_id == part.id)
                .unwrap();
            assert_eq!(row.quantity, part.quantity);
            assert_eq!(row.cabinet_id, cabinet);
        }
    }
}

#[test]
fn group_and_unknown_issues_use_original_ownership_in_independent_scopes() {
    use sawdraft::{application::scoped_export, cutting, estimate, model::*};
    let mut p = ready_priced_scopes();
    p.rooms[0].runs[0].built_ins.push(BuiltInGroup {
        id: "group".into(),
        name: "Group".into(),
        row: 0,
        offset: Length::ZERO,
        width: l("30"),
        depth: l("12"),
        height: l("30"),
        base_height: Length::ZERO,
        top_trim: Length::ZERO,
        ceiling_allowance: Length::ZERO,
        side_allowance: Length::ZERO,
        auto_height: false,
        construction_verified: true,
        source: "fixture".into(),
        columns: vec![BuiltInColumn {
            width: None,
            modules: vec!["affected".into()],
        }],
        crown: None,
        full_height: None,
    });
    let source = Session::new(p).report_source();
    for entity in ["group", "unknown-entity"] {
        // Inject an issue at the calculation boundary to exercise the unknown fallback,
        // independently of which engine validation currently emits a particular category.
        let mut design = source.design().clone();
        design.issues = vec![Issue {
            severity: Severity::Provisional,
            entity_id: entity.into(),
            field: "fixture".into(),
            message: "No ownership facts in prose".into(),
        }];
        let whole = estimate::estimate(
            source.project(),
            &design,
            &cutting::optimize(source.project(), &design),
        );
        for id in ["affected", "sound"] {
            let incomplete = entity == "unknown-entity" || id == "affected";
            let cost = whole
                .scopes
                .iter()
                .find(|s| s.scope == "cabinet" && s.id == id)
                .unwrap();
            assert_eq!(cost.purchase_total_cents.is_none(), incomplete);
            let (p, d) = scoped_export(source.project(), &design, "cabinet", id).unwrap();
            assert_eq!(!d.issues.is_empty(), incomplete);
            let estimate = estimate::estimate(&p, &d, &cutting::optimize(&p, &d));
            assert_eq!(estimate.purchase_total_cents.is_none(), incomplete);
        }
    }
}
