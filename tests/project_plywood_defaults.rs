//! Issue #50 contract: optional project `plywood_defaults` contains `general`
//! (family ID) and sparse `roles` keyed by MaterialRole's snake_case names.
//! Use Session's existing candidate boundary; no new mutation API is needed.
use sawdraft::{
    application::Session, bookcase, construction::MaterialRole, cutting, defaults, estimate,
    measure::Length, model::*, persistence, project_work,
};
use serde_json::{Value, json};

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].ceiling = l("108");
    let mut run = Run::new("Plywood wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    for (id, kind, offset) in [
        ("upper", CabinetKind::Upper, "0"),
        ("base", CabinetKind::Base, "40"),
    ] {
        let mut c = Cabinet::preset(kind, id);
        c.id = id.into();
        c.width = l("30");
        c.offset = l(offset);
        if id == "base" {
            let mut custom = p.profiles[0].clone();
            custom.frame_width = l("1 3/4");
            custom.back_setback = l("1");
            custom.revision = 42;
            c.profile_override = Some(custom);
        }
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    // Physical products deliberately have uninformative labels: explicit nominal
    // variant keys, never names or actual-thickness equality, select each product.
    let mut variants = vec![];
    for (nominal, actual, id) in [
        ("3/4", "23/32", "walnut34"),
        ("5/8", "5/8", "walnut58"),
        ("1/2", "1/2", "walnut12"),
        ("1/4", "7/32", "walnut14"),
    ] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = id.into();
        m.name = "Sheet product".into();
        m.nominal = "Supplier label is not a requirement key".into();
        m.thickness = l(actual);
        p.materials.push(m);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply34")
            .unwrap()
            .clone();
        stock.id = format!("stock-{id}");
        stock.material_id = id.into();
        p.stocks.push(stock);
        variants.push(PlywoodVariant {
            nominal_thickness: l(nominal),
            material_id: id.into(),
        });
    }
    p.plywood_families = vec![
        PlywoodFamily {
            id: "walnut".into(),
            name: "Walnut".into(),
            variants,
            appearance: None,
        },
        PlywoodFamily {
            id: "back-only".into(),
            name: "Back option".into(),
            variants: vec![PlywoodVariant {
                nominal_thickness: l("1/4"),
                material_id: "ply14".into(),
            }],
            appearance: None,
        },
        PlywoodFamily {
            id: "unavailable".into(),
            name: "Awaiting measured products".into(),
            variants: vec![],
            appearance: None,
        },
    ];
    p
}

fn selected(p: &Project, selection: Value) -> Project {
    let mut value = serde_json::to_value(p).unwrap();
    if selection.is_null() {
        value.as_object_mut().unwrap().remove("plywood_defaults");
    } else {
        value["plywood_defaults"] = selection;
    }
    serde_json::from_value(value)
        .expect("project must support sparse plywood_defaults at the Session candidate boundary")
}
fn selection(p: &Project) -> Value {
    serde_json::to_value(p).unwrap()["plywood_defaults"].clone()
}
fn apply(s: &mut Session, choice: Value) {
    let preview = s.preview_project(selected(s.project(), choice));
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
fn part<'a>(d: &'a Design, cabinet: &str, role: &str) -> &'a Part {
    d.parts
        .iter()
        .find(|p| p.cabinet_id == cabinet && p.role == role)
        .unwrap_or_else(|| panic!("missing {cabinet} {role}"))
}
fn material<'a>(p: &'a Project, cabinet: &str, role: MaterialRole) -> Option<&'a Material> {
    p.construction(p.cabinet(cabinet).unwrap().2)
        .unwrap()
        .material(role)
}
fn reopened(p: &Project) -> Project {
    let path = std::env::temp_dir().join(format!("project-plywood-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(p, &path).unwrap();
    let result = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    result
}

#[test]
fn general_and_role_defaults_use_nominal_variants_without_changing_envelopes_or_recipes() {
    let mut s = Session::new(fixture());
    let original = s.project().clone();
    let original_design = s.design().clone();
    // Upper top/bottom butt between sides: 30 - 2*(3/4) = 28 1/2.
    assert_eq!(part(s.design(), "upper", "case-bottom").width, l("28 1/2"));
    apply(&mut s, json!({"roles":{"back":"walnut"}}));
    assert_eq!(
        part(s.design(), "upper", "case-bottom").material_id,
        "ply34"
    );
    assert_eq!(
        material(s.project(), "upper", MaterialRole::Back)
            .unwrap()
            .id,
        "walnut14"
    );
    assert_eq!(selection(s.project()), json!({"roles":{"back":"walnut"}}));

    apply(
        &mut s,
        json!({"general":"walnut", "roles":{"back":"back-only", "drawer_panel":"back-only"}}),
    );
    // back-only has no 1/2 variant: a per-role choice must not fall through to
    // the general family, even though that family could satisfy the requirement.
    assert!(material(s.project(), "base", MaterialRole::DrawerPanel).is_none());
    apply(
        &mut s,
        json!({"general":"walnut", "roles":{"back":"back-only"}}),
    );
    for id in ["upper", "base"] {
        for (role, expected) in [
            (MaterialRole::Case, "walnut34"),
            (MaterialRole::Back, "ply14"),
            (MaterialRole::Drawer, "walnut58"),
            (MaterialRole::DrawerBottom, "walnut14"),
            (MaterialRole::DrawerPanel, "walnut12"),
            (MaterialRole::DoorPanel, "walnut14"),
            (MaterialRole::Frame, "poplar"),
        ] {
            assert_eq!(material(s.project(), id, role).unwrap().id, expected);
        }
        assert_eq!(
            s.project().cabinet(id).unwrap().2,
            original.cabinet(id).unwrap().2,
            "material defaults must not pin or rewrite cabinets or their envelope"
        );
    }
    assert_eq!(s.project().profiles, original.profiles);
    assert_eq!(s.project().hardware, original.hardware);
    assert_eq!(s.project().hardware_defaults, original.hardware_defaults);
    assert_eq!(s.project().stocks, original.stocks);
    // 30 - 2*(23/32) = 28 9/16, using exact rational dimensions.
    let bottom = part(s.design(), "upper", "case-bottom");
    assert_eq!(
        (bottom.width, bottom.finished_width, bottom.thickness),
        (l("28 9/16"), l("28 9/16"), l("23/32"))
    );
    assert_eq!(bottom.origin[0], l("23/32"));
    assert_eq!(
        part(s.design(), "base", "drawer-side").material_id,
        "walnut58"
    );
    assert_eq!(
        part(s.design(), "base", "drawer-bottom").material_id,
        "walnut14"
    );
    assert_eq!(
        part(s.design(), "base", "front-panel").material_id,
        "walnut12"
    );
    assert_eq!(
        part(s.design(), "upper", "front-panel").material_id,
        "walnut14"
    );
    assert_eq!(part(s.design(), "upper", "case-back").material_id, "ply14");
    let sides: Vec<_> = s
        .design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == "upper" && p.role == "case-side")
        .collect();
    assert_eq!(sides.len(), 2);
    assert!(
        sides
            .iter()
            .all(|p| p.thickness == l("23/32") && p.quantity == 1)
    );
    assert_eq!(
        sides.iter().map(|p| p.origin[0]).max().unwrap(),
        l("29 9/32")
    );
    assert!(sides.iter().all(|p| {
        p.machining
            .iter()
            .any(|m| m.kind == "groove" && m.width == l("1/4"))
    }));
    apply(&mut s, Value::Null);
    assert_eq!(
        serde_json::to_value(s.design()).unwrap(),
        serde_json::to_value(original_design).unwrap()
    );
}

#[test]
fn unresolved_variants_allow_bookcase_planning_but_never_complete_production_totals() {
    // Positive pricing control: no pre-existing missing prices or bookcase
    // provisional construction may explain this complete -> incomplete change.
    let mut priced = fixture();
    priced.rooms[0].runs[0].cabinets.retain(|c| c.id == "upper");
    let upper = priced.cabinet_mut("upper").unwrap();
    upper.mounting_fasteners = Some(4);
    upper.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    for stock in &mut priced.stocks {
        stock.price_cents = Some(1000);
    }
    for hardware in &mut priced.hardware {
        hardware.price_cents = Some(100);
    }
    for offer in priced.hardwood_purchasing.values_mut() {
        offer.price_per_board_foot_cents = Some(500);
    }
    let mut priced = Session::new(priced);
    let cuts = cutting::optimize(priced.project(), priced.design());
    let cost = estimate::estimate(priced.project(), priced.design(), &cuts);
    assert!(
        cost.purchase_total_cents.is_some(),
        "pricing control: {:?}",
        cost.issues
    );
    assert!(cost.consumed_total_cents.is_some());
    apply(&mut priced, json!({"roles":{"back":"unavailable"}}));
    assert!(material(priced.project(), "upper", MaterialRole::Back).is_none());
    assert!(
        priced
            .design()
            .parts
            .iter()
            .filter(|p| p.role == "case-back")
            .all(|p| !p.ready)
    );
    let cuts = cutting::optimize(priced.project(), priced.design());
    let cost = estimate::estimate(priced.project(), priced.design(), &cuts);
    assert!(cost.purchase_total_cents.is_none());
    assert!(cost.consumed_total_cents.is_none());
    let (p, root) = bookcase::add(&fixture(), "wall", 0, l("80"), l("30"), None).unwrap();
    for choice in [
        json!({"general":"walnut", "roles":{"back":"unavailable"}}),
        json!({"general":"unavailable"}),
    ] {
        let mut s = Session::new(p.clone());
        let before = s.project().clone();
        let ids = bookcase::group(&before, &root).unwrap().2.columns[0]
            .modules
            .clone();
        assert!(ids.len() > 1);
        let preview = s.preview_project(selected(s.project(), choice.clone()));
        assert_eq!(s.project(), &before);
        assert!(
            preview.blocking_errors().is_empty(),
            "missing variants must not reject planning: {:?}",
            preview.blocking_errors()
        );
        s.apply(preview).unwrap();
        assert_eq!(selection(s.project()), choice);
        assert_eq!(
            bookcase::group(s.project(), &root).unwrap().2,
            bookcase::group(&before, &root).unwrap().2
        );
        for id in &ids {
            assert_eq!(
                s.project().cabinet(id).unwrap().2,
                before.cabinet(id).unwrap().2
            );
            assert!(material(s.project(), id, MaterialRole::Back).is_none());
            if choice["general"] == "unavailable" {
                assert!(material(s.project(), id, MaterialRole::Case).is_none());
                assert!(
                    s.design()
                        .parts
                        .iter()
                        .filter(|p| p.cabinet_id == *id
                            && (p.role.starts_with("case-") || p.role == "shelf"))
                        .all(|p| !p.ready)
                );
            } else {
                assert_eq!(
                    material(s.project(), id, MaterialRole::Case).unwrap().id,
                    "walnut34"
                );
            }
        }
        assert!(
            s.design()
                .issues
                .iter()
                .any(|i| i.severity == Severity::Provisional
                    && (i.message.contains("unavailable")
                        || i.message.contains("Awaiting measured products"))),
            "identify the unresolved selected family, not a substituted product"
        );
        assert!(
            s.design()
                .parts
                .iter()
                .filter(|p| p.role == "case-back")
                .all(|p| !p.ready)
        );
        let cuts = cutting::optimize(s.project(), s.design());
        let cost = estimate::estimate(s.project(), s.design(), &cuts);
        assert!(cost.purchase_total_cents.is_none());
        assert!(cost.consumed_total_cents.is_none());
        let loaded = reopened(s.project());
        assert_eq!(&loaded, s.project());
        let retry = s.preview_project(loaded);
        assert!(retry.blocking_errors().is_empty());
        assert_eq!(retry.project(), s.project());
    }
}

#[test]
fn impossible_known_variant_fit_is_rejected_atomically_instead_of_resizing() {
    let mut s = Session::new(fixture());
    let before = s.project().clone();
    let mut candidate = selected(&before, json!({"general":"walnut"}));
    // A known 16-inch physical side cannot fit twice in a 30-inch case.
    candidate
        .materials
        .iter_mut()
        .find(|m| m.id == "walnut34")
        .unwrap()
        .thickness = l("16");
    let preview = s.preview_project(candidate);
    assert!(
        s.validate_change(&preview).is_err(),
        "known impossible side fit must block Apply"
    );
    assert_eq!(preview.project().cabinet("upper").unwrap().2.width, l("30"));
    assert!(s.apply(preview).is_err());
    assert_eq!(s.project(), &before);
    assert!(!s.dirty);
    assert!(!s.can_undo());
    // Catalog references are different from a valid family lacking a variant.
    let bad = selected(&before, json!({"roles":{"back":"not-a-family"}}));
    assert!(s.apply(s.preview_project(bad)).is_err());
    assert_eq!(s.project(), &before);
}

#[test]
fn sparse_choices_cancel_undo_and_reopen_preserve_physical_work_and_supply() {
    let mut s = Session::new(fixture());
    let original = s.project().clone();
    let started = part(s.design(), "upper", "case-bottom").clone();
    s.record_part_quantities(&started.id, 1, 1).unwrap();
    let cuts = cutting::optimize(s.project(), s.design());
    let cost = estimate::estimate(s.project(), s.design(), &cuts);
    let buying = project_work::procurement(s.project(), s.design(), &cuts, &cost, &s.project().id);
    s.record_material(MaterialRecord {
        id: "receipt".into(),
        scope_id: s.project().id.clone(),
        basis: buying.rows[0].basis.clone(),
        available_quantity: 0.,
        ordered_quantity: 1.,
        received_quantity: 1.,
        source: "Test receipt".into(),
        recorded_revision: 0,
    })
    .unwrap();
    s.record_handoff().unwrap();
    let before = s.project().clone();
    // Explicit matching-parent role must survive future parent changes.
    let choice = json!({"general":"walnut", "roles":{"back":"walnut"}});
    let preview = s.preview_project(selected(&before, choice.clone()));
    assert!(
        preview
            .impacts()
            .iter()
            .any(|i| i.part_id == started.id && i.before == started)
    );
    assert_eq!(s.project(), &before);
    drop(preview); // Cancellation is dropping the prepared candidate.
    assert_eq!(s.project(), &before);
    apply(&mut s, choice.clone());
    let accepted = s.project().clone();
    assert_eq!(accepted.progress, before.progress);
    assert_eq!(accepted.material_records, before.material_records);
    assert_eq!(accepted.workshop_handoff, before.workshop_handoff);
    assert_eq!(accepted.rooms, original.rooms, "no per-cabinet pinning");
    assert_eq!(selection(&accepted), choice);
    let no_op = s.preview_project(accepted.clone());
    s.apply(no_op).unwrap();
    assert_eq!(s.project(), &accepted);
    assert_eq!(reopened(&accepted), accepted);
    apply(&mut s, json!({"roles":{"back":"walnut"}}));
    assert_eq!(
        material(s.project(), "upper", MaterialRole::Case)
            .unwrap()
            .id,
        "ply34"
    );
    assert_eq!(
        material(s.project(), "upper", MaterialRole::Back)
            .unwrap()
            .id,
        "walnut14"
    );
    assert!(s.undo());
    assert_eq!(selection(s.project()), choice);
    assert!(s.undo());
    assert!(selection(s.project()).is_null() || selection(s.project()) == json!({}));
    assert_eq!(part(s.design(), "upper", "case-bottom").width, l("28 1/2"));
    assert_eq!(s.project().progress, before.progress);
    assert_eq!(s.project().material_records, before.material_records);
    assert_eq!(s.project().workshop_handoff, before.workshop_handoff);
    assert!(s.redo());
    assert_eq!(selection(s.project()), choice);
    assert_eq!(part(s.design(), "upper", "case-bottom").id, started.id);
    assert_eq!(s.project().progress, before.progress);
}

#[test]
fn portable_clones_capture_resolved_and_unresolved_roles_and_remap_conflicting_ids() {
    for unresolved in [false, true] {
        let mut source = Session::new(fixture());
        let back = if unresolved {
            "unavailable"
        } else {
            "back-only"
        };
        apply(
            &mut source,
            json!({"general":"walnut", "roles":{"back":back}}),
        );
        let before = source.project().clone();
        let document = persistence::cabinet_document(source.project(), "upper").unwrap();
        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(persistence::parse_cabinet(&text).unwrap(), document);
        assert_eq!(
            source.project(),
            &before,
            "export only captures defaults in the clone"
        );
        assert!(
            before
                .cabinet("upper")
                .unwrap()
                .2
                .profile_override
                .is_none()
        );
        let mut destination = fixture();
        destination
            .materials
            .iter_mut()
            .find(|m| m.id == "walnut34")
            .unwrap()
            .thickness = l("3/4");
        for family in &mut destination.plywood_families {
            family.name = format!("Destination {}", family.name);
        }
        let mut target = Session::new(destination);
        let original = target.project().clone();
        let room = original.rooms[0].id.clone();
        let preview = target.preview_import(&text, &room, "wall").unwrap();
        assert_eq!(target.project(), &original);
        target.apply(preview).unwrap();
        let imported = target.project().rooms[0].runs[0]
            .cabinets
            .last()
            .unwrap()
            .id
            .clone();
        assert_ne!(imported, "upper");
        let actual = material(target.project(), &imported, MaterialRole::Case).unwrap();
        assert_ne!(actual.id, "walnut34");
        assert_eq!(actual.thickness, l("23/32"));
        assert_eq!(
            target.project().material("walnut34").unwrap().thickness,
            l("3/4")
        );
        assert_eq!(
            part(target.design(), &imported, "case-bottom").width,
            l("28 9/16")
        );
        assert_eq!(
            material(target.project(), "upper", MaterialRole::Case)
                .unwrap()
                .id,
            "ply34"
        );
        if unresolved {
            assert!(material(target.project(), &imported, MaterialRole::Back).is_none());
            assert!(
                target
                    .design()
                    .issues
                    .iter()
                    .any(|i| i.severity == Severity::Provisional)
            );
        } else {
            assert_eq!(
                material(target.project(), &imported, MaterialRole::Back)
                    .unwrap()
                    .thickness,
                l("1/4")
            );
        }
        let family = target
            .project()
            .plywood_families
            .iter()
            .find(|f| f.name == "Walnut")
            .unwrap();
        assert_ne!(family.id, "walnut");
        let back_name = if unresolved {
            "Awaiting measured products"
        } else {
            "Back option"
        };
        let family = target
            .project()
            .plywood_families
            .iter()
            .find(|f| f.name == back_name)
            .unwrap();
        assert_ne!(family.id, back);
        if unresolved {
            assert!(family.variants.is_empty());
        }
        // Only the portable clone captures context; existing destination cabinets
        // continue inheriting changes to their own project.
        apply(&mut target, json!({"general":"unavailable"}));
        assert!(material(target.project(), "upper", MaterialRole::Case).is_none());
        assert_eq!(
            material(target.project(), &imported, MaterialRole::Case)
                .unwrap()
                .thickness,
            l("23/32")
        );
        assert_eq!(
            material(target.project(), &imported, MaterialRole::Back).is_none(),
            unresolved
        );
        persistence::validate_references(target.project()).unwrap();
        assert_eq!(reopened(target.project()), *target.project());
        // Re-export must retain context too, not merely the first import's output.
        let again = persistence::cabinet_document(target.project(), &imported).unwrap();
        let mut third = Session::new(fixture());
        let room = third.project().rooms[0].id.clone();
        let preview = third
            .preview_import(&serde_json::to_string(&again).unwrap(), &room, "wall")
            .unwrap();
        third.apply(preview).unwrap();
        let id = &third.project().rooms[0].runs[0].cabinets.last().unwrap().id;
        assert_eq!(
            material(third.project(), id, MaterialRole::Case)
                .unwrap()
                .thickness,
            l("23/32")
        );
        assert_eq!(
            material(third.project(), id, MaterialRole::Back).is_none(),
            unresolved
        );
        assert_eq!(source.project(), &before);
    }
}
