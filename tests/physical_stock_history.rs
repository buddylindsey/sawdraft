use sawdraft::{application::Session, defaults, measure::Length, model::*, persistence};

fn apply(s: &mut Session, p: Project) {
    s.apply(s.preview_project(p)).unwrap();
}
fn stock(p: &Project, kind: StockKind) -> Stock {
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply34")
        .unwrap()
        .clone();
    stock.id = "physical".into();
    stock.kind = kind;
    stock.existing = kind != StockKind::Offcut;
    stock.available = Some(1);
    stock
}

#[test]
fn newly_recorded_material_and_owned_sheet_survive_both_history_directions() {
    for kind in [StockKind::Sheet, StockKind::Offcut] {
        let mut s = Session::new(defaults::legacy_project());
        let mut p = s.project().clone();
        let mut material = p.material("ply34").unwrap().clone();
        material.id = "new-wood".into();
        let mut owned = stock(&p, kind);
        owned.material_id = material.id.clone();
        p.materials.push(material.clone());
        p.stocks.push(owned.clone());
        apply(&mut s, p);
        for redo in [false, true, false] {
            assert!(if redo { s.redo() } else { s.undo() });
            assert_eq!(s.project().material(&material.id), Some(&material));
            assert_eq!(
                s.project().stocks.iter().find(|x| x.id == owned.id),
                Some(&owned)
            );
            persistence::validate_references(s.project()).unwrap();
        }
    }
}

#[test]
fn stock_corrections_survive_history_while_supplier_offers_follow_design_history() {
    let mut p = defaults::legacy_project();
    p.stocks.push(stock(&p, StockKind::Offcut));
    let mut s = Session::new(p);
    let mut p = s.project().clone();
    p.name = "Changed design".into();
    let mut offer = p.stocks[0].clone();
    offer.id = "new-offer".into();
    p.stocks.push(offer);
    apply(&mut s, p);
    let mut p = s.project().clone();
    let owned = p.stocks.iter_mut().find(|s| s.id == "physical").unwrap();
    owned.material_id = "ply14".into();
    owned.width = Length::whole(20);
    owned.length = Length::whole(30);
    owned.available = Some(0);
    let corrected = owned.clone();
    apply(&mut s, p);
    assert!(s.undo());
    assert!(s.undo());
    assert!(!s.project().stocks.iter().any(|x| x.id == "new-offer"));
    assert_eq!(
        s.project().stocks.iter().find(|x| x.id == "physical"),
        Some(&corrected)
    );
    assert!(s.redo());
    assert!(s.project().stocks.iter().any(|x| x.id == "new-offer"));
    assert_eq!(
        s.project().stocks.iter().find(|x| x.id == "physical"),
        Some(&corrected)
    );
}

#[test]
fn labels_prices_and_supplier_metadata_remain_editable_with_owned_stock() {
    let mut p = defaults::legacy_project();
    p.stocks.push(stock(&p, StockKind::Sheet));
    let mut s = Session::new(p);
    let mut p = s.project().clone();
    let m = p.materials.iter_mut().find(|m| m.id == "ply34").unwrap();
    m.name = "Updated display name".into();
    m.nominal = "Nominal label".into();
    m.purchase_allowance_percent = 7.;
    // Sheet stock does not use rough board thickness.
    m.rough_thickness = Length::whole(2);
    let offer = p
        .stocks
        .iter_mut()
        .find(|s| s.material_id == "ply34" && !s.existing)
        .unwrap();
    offer.price_cents = Some(12345);
    offer.supplier = "Updated supplier".into();
    apply(&mut s, p);
    assert!(s.undo());
    assert!(s.redo());
    assert_eq!(
        s.project().material("ply34").unwrap().name,
        "Updated display name"
    );
}

#[test]
fn physical_material_edits_are_rejected_atomically_for_owned_sheets_and_boards() {
    for field in ["thickness", "grain", "kind", "board"] {
        let mut p = defaults::legacy_project();
        let mut owned = stock(&p, StockKind::Sheet);
        if field == "board" {
            owned.kind = StockKind::Board;
            owned.material_id = p
                .materials
                .iter()
                .find(|m| m.kind == MaterialKind::Hardwood)
                .unwrap()
                .id
                .clone();
        }
        let material_id = owned.material_id.clone();
        p.stocks.push(owned);
        let mut s = Session::new(p);
        let mut p = s.project().clone();
        p.name = "Undoable design".into();
        apply(&mut s, p);
        assert!(s.undo());
        let before = s.project().clone();
        let mut p = before.clone();
        let m = p
            .materials
            .iter_mut()
            .find(|m| m.id == material_id)
            .unwrap();
        match field {
            "thickness" => m.thickness = Length::whole(2),
            "grain" => {
                m.grain = if m.grain == Grain::Any {
                    Grain::AlongLength
                } else {
                    Grain::Any
                }
            }
            "kind" => m.kind = MaterialKind::Hardwood,
            _ => m.rough_thickness = Length::whole(3),
        }
        let error = s.apply(s.preview_project(p)).unwrap_err();
        assert!(error.contains("physical"), "{error}");
        assert_eq!(s.project(), &before);
        assert!(s.redo());
        assert_eq!(s.project().name, "Undoable design");
    }
}

#[test]
fn incompatible_history_transition_leaves_state_and_stacks_intact() {
    let mut s = Session::new(defaults::legacy_project());
    let mut p = s.project().clone();
    p.materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = Length::whole(1);
    apply(&mut s, p);
    let mut p = s.project().clone();
    p.stocks.push(stock(&p, StockKind::Sheet));
    apply(&mut s, p);
    assert!(s.undo()); // Inventory survives, the catalog is still compatible.
    let before = s.project().clone();
    assert!(!s.undo()); // The next snapshot would reinterpret the owned sheet.
    assert_eq!(s.project(), &before);
    assert!(s.can_undo());
    assert!(s.can_redo());
    assert!(s.redo()); // The failed undo did not consume the redo entry.
    assert_eq!(
        s.project().material("ply34").unwrap().thickness,
        Length::whole(1)
    );
}

#[test]
fn clearing_owned_flag_survives_surrounding_design_undo_and_redo() {
    let mut p = defaults::legacy_project();
    p.stocks.push(stock(&p, StockKind::Sheet));
    let mut s = Session::new(p);
    let mut p = s.project().clone();
    p.name = "Before correction".into();
    apply(&mut s, p);
    let mut p = s.project().clone();
    let entry = p.stocks.iter_mut().find(|s| s.id == "physical").unwrap();
    entry.existing = false;
    let corrected = entry.clone();
    apply(&mut s, p);
    let mut p = s.project().clone();
    p.name = "After correction".into();
    apply(&mut s, p);

    for redo in [false, false, false, true, true, true] {
        assert!(if redo { s.redo() } else { s.undo() });
        assert_eq!(
            s.project().stocks.iter().find(|s| s.id == "physical"),
            Some(&corrected),
            "design history must not restore owned-stock credit"
        );
        persistence::validate_references(s.project()).unwrap();
    }
}

#[test]
fn reused_supplier_id_cannot_collide_with_retained_physical_material_on_undo() {
    let mut p = defaults::legacy_project();
    let mut offer = p.stocks[0].clone();
    offer.id = "reused-id".into();
    offer.existing = false;
    p.stocks.push(offer);
    persistence::validate_references(&p).unwrap();
    let mut s = Session::new(p);
    let removal = s.preview_remove_stock("reused-id").unwrap();
    s.apply(removal).unwrap();
    let mut p = s.project().clone();
    let mut material = p.material("ply34").unwrap().clone();
    material.id = "reused-id".into();
    let mut offcut = stock(&p, StockKind::Offcut);
    offcut.material_id = material.id.clone();
    p.materials.push(material);
    p.stocks.push(offcut);
    persistence::validate_references(&p).unwrap();
    apply(&mut s, p);
    assert!(s.undo());
    persistence::validate_references(s.project()).unwrap();
    let before = s.project().clone();
    assert!(
        !s.undo(),
        "restoring the offer would duplicate the material ID"
    );
    assert_eq!(s.project(), &before);
    assert!(s.can_undo());
    assert!(s.can_redo());
    persistence::validate_references(s.project()).unwrap();
    assert!(s.redo(), "failed Undo must retain the redo entry");
    assert!(s.undo());
    assert!(!s.undo(), "failed Undo must retain the blocked undo entry");
    persistence::validate_references(s.project()).unwrap();
}

#[test]
fn corrected_stock_survives_the_original_supplier_snapshot() {
    let mut p = defaults::legacy_project();
    let mut supplier = stock(&p, StockKind::Sheet);
    supplier.existing = false;
    supplier.width = Length::whole(48);
    p.stocks.push(supplier);
    let mut s = Session::new(p);
    let mut p = s.project().clone();
    p.stocks
        .iter_mut()
        .find(|s| s.id == "physical")
        .unwrap()
        .existing = true;
    apply(&mut s, p);
    let mut p = s.project().clone();
    let entry = p.stocks.iter_mut().find(|s| s.id == "physical").unwrap();
    entry.existing = false;
    entry.width = Length::whole(20);
    let corrected = entry.clone();
    apply(&mut s, p);

    for redo in [false, false, true, true, false, false] {
        assert!(if redo { s.redo() } else { s.undo() });
        assert_eq!(
            s.project().stocks.iter().find(|s| s.id == "physical"),
            Some(&corrected),
            "the original supplier snapshot must not erase a physical correction"
        );
        persistence::validate_references(s.project()).unwrap();
    }
}

#[test]
fn supplier_only_dimensions_follow_design_history() {
    let mut p = defaults::legacy_project();
    let mut supplier = stock(&p, StockKind::Sheet);
    supplier.existing = false;
    supplier.width = Length::whole(48);
    p.stocks.push(supplier.clone());
    let mut s = Session::new(p);
    let mut p = s.project().clone();
    let entry = p.stocks.iter_mut().find(|s| s.id == "physical").unwrap();
    entry.width = Length::whole(20);
    let changed = entry.clone();
    apply(&mut s, p);
    assert!(s.undo());
    assert_eq!(
        s.project().stocks.iter().find(|s| s.id == "physical"),
        Some(&supplier)
    );
    assert!(s.redo());
    assert_eq!(
        s.project().stocks.iter().find(|s| s.id == "physical"),
        Some(&changed)
    );
}
