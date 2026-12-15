use sawdraft::{
    application::Session, cutting, defaults, estimate, model::*, persistence, project_work,
};
fn fixture(cabinet: bool) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Workshop wall", RunKind::Wall);
    r.id = "wall".into();
    if cabinet {
        let mut c = Cabinet::preset(CabinetKind::Base, "Drawers");
        c.id = "cab".into();
        r.cabinets.push(c);
    }
    p.rooms[0].runs = vec![r];
    let mut unused = p.hardware[0].clone();
    unused.id = "unused".into();
    unused.name = "Unused alternate product".into();
    unused.accessories.clear();
    p.hardware.push(unused);
    p
}
fn record(p: &Project, basis: SupplyBasis) -> MaterialRecord {
    MaterialRecord {
        id: "record".into(),
        scope_id: p.id.clone(),
        basis,
        available_quantity: 0.,
        ordered_quantity: 0.,
        received_quantity: 0.,
        source: "Historical shop record".into(),
        recorded_revision: p.revision,
    }
}
fn facts(s: &Session) -> serde_json::Value {
    serde_json::json!([
        s.project().progress,
        s.project().build_history,
        s.project().material_records,
        s.project().workshop_handoff
    ])
}
#[test]
fn unused_product_removal_preserves_physical_facts_and_handoff_and_supports_undo_redo() {
    let mut s = Session::new(fixture(true));
    let ready = s
        .design()
        .parts
        .iter()
        .find(|p| p.ready)
        .unwrap()
        .id
        .clone();
    s.mark_progress(&ready, BuildState::Cut).unwrap();
    s.record_handoff().unwrap();
    let basis = project_work::source_basis(s.project());
    let before = s.project().clone();
    let physical = facts(&s);
    let preview = s.preview_remove_hardware("unused").unwrap();
    assert!(s.project().hardware_item("unused").is_some());
    s.apply(preview).unwrap();
    assert!(s.project().hardware_item("unused").is_none());
    assert_eq!(facts(&s), physical);
    assert_ne!(project_work::source_basis(s.project()), basis);
    assert!(s.undo());
    let mut restored = s.project().clone();
    restored.revision = before.revision;
    assert_eq!(restored, before);
    assert!(s.redo());
    assert!(s.project().hardware_item("unused").is_none());
    assert_eq!(facts(&s), physical);
    let encoded = serde_json::to_string(s.project()).unwrap();
    let reloaded = persistence::parse_project(&encoded).unwrap();
    assert_eq!(reloaded, *s.project());
}
#[test]
fn hardware_live_reference_families_prevent_removal_without_changing_state() {
    for family in 0..7 {
        let mut p = fixture(true);
        match family {
            0 => p.hardware_defaults.slide_id = Some("unused".into()),
            1 => p.rooms[0].runs[0].cabinets[0].slide_id = "unused".into(),
            2 => {
                p.rooms[0].runs[0].cabinets[0].sections[0].fronts[0].slide_id =
                    Some("unused".into())
            }
            3 => p.hardware[0].accessories.push(AccessoryRequirement {
                hardware_id: "unused".into(),
                quantity: 1,
            }),
            4 => p.profiles[0].pull_bolt_id = Some("unused".into()),
            5 => {
                let mut profile = p.profiles[0].clone();
                profile.pull_bolt_id = Some("unused".into());
                p.rooms[0].runs[0].cabinets[0].profile_override = Some(profile);
            }
            _ => {
                let mut h = p
                    .hardware
                    .iter()
                    .find(|h| h.kind == HardwareKind::Pull)
                    .unwrap()
                    .clone();
                h.id = "other-pull".into();
                h.pull = Some(PullRules {
                    fixing_count: 2,
                    hole_spacing: None,
                    bolt_hardware_id: "unused".into(),
                });
                p.hardware.push(h);
            }
        }
        persistence::validate_references(&p).unwrap();
        let s = Session::new(p);
        let before = s.project().clone();
        assert!(
            s.preview_remove_hardware("unused").is_err(),
            "family {family}"
        );
        assert_eq!(s.project(), &before);
    }
}
#[test]
fn historical_product_record_blocks_removal_even_when_revision_and_quantities_differ() {
    let mut p = fixture(false);
    let basis = SupplyBasis::Hardware {
        hardware_id: "unused".into(),
        revision: 99,
        unit: PriceUnit::Package,
        package_quantity: 20,
    };
    p.material_records.push(record(&p, basis));
    let s = Session::new(p);
    let before = s.project().clone();
    assert!(
        s.preview_remove_hardware("unused")
            .unwrap_err()
            .contains("recorded")
    );
    assert_eq!(s.project(), &before);
}
#[test]
fn unused_supplier_offer_removal_is_previewed_undoable_and_stale_previews_are_rejected() {
    let mut p = fixture(false);
    let mut stock = p.stocks[0].clone();
    stock.id = "unused-stock".into();
    stock.name = "Unused supplier option".into();
    p.stocks.push(stock);
    let mut s = Session::new(p);
    let preview = s.preview_remove_stock("unused-stock").unwrap();
    s.apply(preview).unwrap();
    assert!(!s.project().stocks.iter().any(|s| s.id == "unused-stock"));
    s.undo();
    assert!(s.project().stocks.iter().any(|s| s.id == "unused-stock"));
    let stale = s.preview_remove_stock("unused-stock").unwrap();
    let mut changed = s.project().clone();
    changed.name = "Renamed after preview".into();
    s.apply(s.preview_project(changed)).unwrap();
    let before = s.project().clone();
    assert!(s.apply(stale).unwrap_err().contains("out of date"));
    assert_eq!(s.project(), &before);
}
#[test]
fn owned_offcut_and_recorded_shape_cannot_be_removed_as_unused_offers() {
    for family in 0..3 {
        let mut p = fixture(false);
        let id = p.stocks[0].id.clone();
        match family {
            0 => p.stocks[0].existing = true,
            1 => p.stocks[0].kind = StockKind::Offcut,
            _ => {
                let stock = &p.stocks[0];
                let material = p.material(&stock.material_id).unwrap();
                let basis = SupplyBasis::Sheet {
                    material_id: material.id.clone(),
                    thickness: material.thickness,
                    width: stock.width,
                    length: stock.length,
                };
                p.material_records.push(record(&p, basis));
            }
        }
        let s = Session::new(p);
        let before = s.project().clone();
        assert!(s.preview_remove_stock(&id).is_err(), "family {family}");
        assert_eq!(s.project(), &before);
    }
}
#[test]
fn currently_mapped_sheet_and_board_offers_are_protected() {
    let mut p = fixture(true);
    for offer in p.hardwood_purchasing.values_mut() {
        offer.mode = HardwoodMode::MeasuredBoards;
    }
    let s = Session::new(p);
    let cuts = cutting::optimize(s.project(), s.design());
    assert!(!cuts.sheets.is_empty());
    assert!(!cuts.boards.is_empty());
    for map in cuts.sheets.iter().chain(&cuts.boards) {
        assert!(
            s.preview_remove_stock(&map.stock_id)
                .unwrap_err()
                .contains("cutting map")
        );
    }
}
#[test]
fn offer_selected_by_procurement_is_protected_even_when_not_on_cut_maps() {
    let mut p = fixture(true);
    // Cutting uses owned sheets; the unconfirmed purchase list selects a
    // supplier for matching demand without placing that offer on a cut map.
    let mut supplier = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply34")
        .unwrap()
        .clone();
    let mapped_id = supplier.id.clone();
    p.stocks
        .iter_mut()
        .find(|s| s.id == mapped_id)
        .unwrap()
        .existing = true;
    supplier.existing = false;
    supplier.id = "priced-supplier".into();
    supplier.price_cents = Some(1000);
    p.stocks.push(supplier);
    let s = Session::new(p);
    let cuts = cutting::optimize(s.project(), s.design());
    let e = estimate::estimate(s.project(), s.design(), &cuts);
    let buying = project_work::procurement(s.project(), s.design(), &cuts, &e, &s.project().id);
    assert!(cuts.sheets.iter().any(|m| m.stock_id == mapped_id));
    assert!(!cuts.sheets.iter().any(|m| m.stock_id == "priced-supplier"));
    assert!(
        buying
            .rows
            .iter()
            .any(|r| r.offers.iter().any(|o| o.stock_id == "priced-supplier"))
    );
    assert!(
        s.preview_remove_stock("priced-supplier")
            .unwrap_err()
            .contains("purchase list")
    );
}
#[test]
fn missing_catalog_entry_requests_are_harmless() {
    let s = Session::new(fixture(false));
    let before = s.project().clone();
    assert!(s.preview_remove_hardware("missing").is_err());
    assert!(s.preview_remove_stock("missing").is_err());
    assert_eq!(s.project(), &before);
}
