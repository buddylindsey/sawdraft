use sawdraft::{
    application::Session, cutting, defaults, drawing, engine, estimate, layout, measure::Length,
    model::*, persistence, planning, project_work,
};
mod support;
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Kitchen wall", RunKind::Wall);
    r.id = "wall".into();
    r.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![r];
    p
}
fn upper() -> Project {
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Upper, "Upper");
    c.id = "upper".into();
    c.width = n("30");
    c.mount_height = n("54");
    c.height = n("54");
    p.rooms[0].runs[0].cabinets.push(c);
    p
}
fn buys(p: &Project) -> project_work::ProcurementSummary {
    let d = engine::calculate(p);
    let cuts = cutting::optimize(p, &d);
    let e = estimate::estimate(p, &d, &cuts);
    project_work::procurement(p, &d, &cuts, &e, &p.id)
}
#[test]
fn two_even_drawers_and_one_tall_front_use_the_same_self_built_box_calculations() {
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Base, "Two drawers");
    c.id = "base".into();
    c.height = n("35");
    c.width = n("30");
    c.sections[0].fronts = planning::drawer_fronts(2);
    p.rooms[0].runs[0].cabinets.push(c);
    let d = engine::calculate(&p);
    let o: Vec<_> = d
        .openings
        .iter()
        .filter(|o| o.cabinet_id == "base")
        .collect();
    // 35 installed - 4 base = 31 case; 3 x 1.5 rails/stiles and 4 x .5 overlays => 28.5 / 2.
    assert_eq!(o.len(), 2);
    assert!(o.iter().all(|o| o.front_height == n("14 1/4")));
    assert_eq!(
        d.parts.iter().filter(|p| p.role == "drawer-side").count(),
        4
    );
    assert_eq!(
        d.parts.iter().filter(|p| p.role == "drawer-bottom").count(),
        2
    );
    p.cabinet_mut("base").unwrap().sections[0].fronts = planning::drawer_fronts(1);
    let d = engine::calculate(&p);
    let o = &d.openings[0];
    assert_eq!(o.front_height, n("29"));
    assert_eq!(
        d.parts.iter().filter(|p| p.role == "drawer-side").count(),
        2
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role == "drawer-side")
            .all(|p| p.finished_width == n("6"))
    );
    assert!(d.issues.iter().any(|i| i.field == "drawer_attachment"));
    assert_eq!(
        d.hardware
            .iter()
            .filter(|h| h.purpose.contains("runner pair"))
            .map(|h| h.quantity)
            .sum::<u32>(),
        1
    );
}
#[test]
fn square_upper_doors_follow_actual_profile_width_overlay_and_gap_and_keep_two_boxes() {
    let mut p = upper();
    p.profiles[0].frame_width = n("1 3/4");
    p.profiles[0].overlay = n("3/8");
    p.profiles[0].door_gap = n("3/16");
    let stacked = planning::stack_upper(&p, "upper", DoorInfill::Wood).unwrap();
    let top = stacked.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.square_top_doors)
        .unwrap();
    // [(30 - 3.5 + .75 - .1875) / 2] + 3.5 - .75 = 16.28125 exterior top height.
    assert_eq!(top.height, n("16 9/32"));
    let d = engine::calculate(&stacked);
    let opening = d.openings.iter().find(|o| o.cabinet_id == top.id).unwrap();
    assert_eq!((opening.front_width - n("3/16")) / 2, opening.front_height);
    assert_eq!(stacked.rooms[0].runs[0].cabinets.len(), 2);
    let lower = stacked.cabinet("upper").unwrap().2;
    assert_eq!(lower.height + top.height, n("54"));
    assert_eq!(lower.mount_height + lower.height, top.mount_height);
    assert!(
        d.parts
            .iter()
            .any(|part| part.cabinet_id == "upper" && part.role == "case-top")
    );
    assert!(
        d.parts
            .iter()
            .any(|part| part.cabinet_id == top.id && part.role == "case-bottom")
    );
}
#[test]
fn stack_width_ceiling_and_drag_apply_atomically_with_history_and_invalid_envelopes_rejected() {
    let p = planning::stack_upper(&upper(), "upper", DoorInfill::Wood).unwrap();
    let top_id = p.rooms[0].runs[0].cabinets[1].id.clone();
    let mut s = Session::new(p);
    let edit = planning::set_stack_width(s.project(), &top_id, n("36")).unwrap();
    let preview = s.preview_project(edit);
    s.apply(preview).unwrap();
    assert_eq!(s.project().cabinet("upper").unwrap().2.width, n("36"));
    assert_eq!(
        s.project().cabinet(&top_id).unwrap().2.height,
        n("18 15/16")
    );
    let moved = layout::move_cabinet(s.project(), &top_id, n("48")).unwrap();
    assert_eq!(moved.cabinet("upper").unwrap().2.offset, n("48"));
    s.apply(s.preview_project(moved)).unwrap();
    let mut edit = s.project().clone();
    edit.rooms[0].runs[0].ceiling_override = Some(n("96"));
    s.apply(s.preview_project(edit)).unwrap();
    let lower = s.project().cabinet("upper").unwrap().2;
    let top = s.project().cabinet(&top_id).unwrap().2;
    assert_eq!(lower.height + top.height, n("42"));
    assert_eq!(lower.mount_height + lower.height + top.height, n("96"));
    let saved = persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(saved, *s.project());
    let before = s.project().clone();
    let mut edit = before.clone();
    edit.rooms[0].runs[0].ceiling_override = Some(n("72"));
    let preview = s.preview_project(edit);
    assert!(s.apply(preview).is_err());
    assert_eq!(*s.project(), before);
    assert!(s.undo());
    assert_eq!(s.project().rooms[0].runs[0].ceiling_override, None);
}
#[test]
fn glass_removes_wood_centers_counts_inserts_and_keeps_frame_retention_provisional() {
    let wood = planning::stack_upper(&upper(), "upper", DoorInfill::Wood).unwrap();
    let top_id = wood.rooms[0].runs[0].cabinets[1].id.clone();
    let original = engine::calculate(&wood);
    assert_eq!(
        original
            .parts
            .iter()
            .filter(|p| p.cabinet_id == top_id && p.role == "front-panel")
            .count(),
        2
    );
    let mut glass = wood.clone();
    glass.cabinet_mut(&top_id).unwrap().sections[0].fronts[0].infill = DoorInfill::Glass;
    planning::ensure_glass_catalog(&mut glass);
    let d = engine::calculate(&glass);
    assert_eq!(
        d.parts
            .iter()
            .filter(|p| p.cabinet_id == top_id && p.role == "front-panel")
            .count(),
        0
    );
    assert_eq!(
        d.parts
            .iter()
            .filter(|p| p.cabinet_id == top_id && p.role == "front-stile")
            .count(),
        4
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.cabinet_id == top_id && p.role.starts_with("front-"))
            .all(|p| !p.ready)
    );
    assert_eq!(
        d.hardware
            .iter()
            .filter(|h| glass
                .hardware_item(&h.hardware_id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert))
            .map(|h| h.quantity)
            .sum::<u32>(),
        2
    );
    let buying = buys(&glass);
    let row = buying
        .rows
        .iter()
        .find(|r| {
            glass
                .hardware_item(&r.id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
        })
        .unwrap();
    assert_eq!(row.purchase_coverage, 2.);
    assert!(row.net_cost_cents.is_none());
    assert!(buying.total_cost_cents.is_none());
    let unaffected_before: Vec<_> = original
        .parts
        .iter()
        .filter(|p| p.cabinet_id == "upper")
        .collect();
    let unaffected_after: Vec<_> = d.parts.iter().filter(|p| p.cabinet_id == "upper").collect();
    assert_eq!(unaffected_before, unaffected_after);
}
#[test]
fn resized_glass_is_not_credited_as_the_old_checked_insert_product() {
    let mut p = planning::stack_upper(&upper(), "upper", DoorInfill::Glass).unwrap();
    let initial = buys(&p);
    let old = initial
        .rows
        .iter()
        .find(|r| {
            p.hardware_item(&r.id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
        })
        .unwrap();
    p.material_records.push(MaterialRecord {
        id: new_id("record"),
        scope_id: p.id.clone(),
        basis: old.basis.clone(),
        available_quantity: 2.,
        ordered_quantity: 0.,
        received_quantity: 0.,
        source: "Checked old inserts".into(),
        recorded_revision: p.revision,
    });
    let mut s = Session::new(p);
    let edit = planning::set_stack_width(s.project(), "upper", n("36")).unwrap();
    s.apply(s.preview_project(edit)).unwrap();
    let buying = buys(s.project());
    let new = buying
        .rows
        .iter()
        .find(|r| {
            s.project()
                .hardware_item(&r.id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
        })
        .unwrap();
    assert_ne!(new.id, old.id);
    assert_eq!(new.confirmed_available, 0.);
    assert_eq!(new.purchase_coverage, 2.);
}
#[test]
fn counter_and_faucet_appearance_changes_drawings_but_not_parts_buy_quantities_or_source_checks() {
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Sink, "Kitchen sink");
    c.id = "sink".into();
    c.width = n("48");
    c.sinks = vec![defaults::example_sink(n("45"), n("48"))];
    p.rooms[0].runs[0].cabinets.push(c);
    assert_eq!(p.rooms[0].runs[0].external_top_thickness, n("1"));
    let before = engine::calculate(&p);
    let basis = project_work::source_basis(&p);
    let drawing = drawing::scene_svg(&drawing::elevation_scene(
        &p, &before, "wall", 0, None, true,
    ));
    let buy = buys(&p);
    p.rooms[0].runs[0].countertop_color = [40, 50, 100];
    let sink = &mut p.cabinet_mut("sink").unwrap().sinks[0];
    sink.faucet_count = 2;
    sink.faucet_style = FaucetStyle::Gooseneck;
    let after = engine::calculate(&p);
    assert_eq!(before.parts, after.parts);
    assert_eq!(
        serde_json::to_value(&before.hardware).unwrap(),
        serde_json::to_value(&after.hardware).unwrap()
    );
    assert_eq!(project_work::source_basis(&p), basis);
    assert_ne!(
        drawing,
        drawing::scene_svg(&drawing::elevation_scene(&p, &after, "wall", 0, None, true))
    );
    assert_eq!(
        serde_json::to_value(buys(&p).rows).unwrap(),
        serde_json::to_value(buy.rows).unwrap()
    );
    let saved = persistence::parse_project(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(saved, p);
}
#[test]
fn sink_shapes_faucet_counts_and_width_suggestion_use_the_measured_envelope() {
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Sink, "Sink");
    c.width = n("36");
    c.sinks = vec![defaults::example_sink(n("45"), n("48"))];
    assert_eq!(planning::sink_cabinet_width(&p, &c), n("48"));
    c.sinks[0].shape = SinkShape::Round;
    c.sinks[0].width = n("18");
    c.sinks[0].depth = n("18");
    c.sinks[0].minimum_cabinet = Some(n("24"));
    c.sinks[0].bowl_width = None;
    c.sinks[0].bowl_front_back = None;
    p.rooms[0].runs[0].cabinets.push(c);
    let saved = serde_json::to_value(&p).unwrap();
    assert!(persistence::parse_project(&saved.to_string()).is_ok());
    let mut bad = saved.clone();
    bad["rooms"][0]["runs"][0]["cabinets"][0]["sinks"][0]["faucet_count"] = 3.into();
    assert!(persistence::parse_project(&bad.to_string()).is_err());
    let mut bad = saved;
    bad["rooms"][0]["runs"][0]["cabinets"][0]["sinks"][0]["depth"] = "20 in".into();
    assert!(persistence::parse_project(&bad.to_string()).is_err());
}
#[test]
fn v4_projects_and_v3_templates_preserve_sizes_and_validate_the_original_contract_first() {
    let mut p = upper();
    p.profiles[0].drawer_rail_default = DrawerRailDefault::FullWidth;
    p.rooms[0].runs[0].external_top_thickness = n("1 1/2");
    let mut old = serde_json::to_value(&p).unwrap();
    support::pre_v5(&mut old);
    old["format_version"] = 4.into();
    let loaded = persistence::parse_project(&old.to_string()).unwrap();
    assert_eq!(loaded.format_version, 24);
    assert_eq!(loaded.rooms[0].runs[0].external_top_thickness, n("1 1/2"));
    assert_eq!(
        loaded.cabinet("upper").unwrap().2,
        p.cabinet("upper").unwrap().2
    );
    old["rooms"][0]["runs"][0]["countertop_color"] = serde_json::json!([100, 100, 100]);
    assert!(persistence::parse_project(&old.to_string()).is_err());
    let doc = persistence::cabinet_document(&p, "upper").unwrap();
    assert_eq!(doc.format_version, 14);
    let mut old = serde_json::to_value(doc).unwrap();
    support::pre_v5(&mut old);
    old["format_version"] = 3.into();
    old["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    let loaded = persistence::parse_cabinet(&old.to_string()).unwrap();
    assert_eq!(loaded.format_version, 14);
    assert_eq!(loaded.cabinet.width, n("30"));
}

#[test]
fn changing_glass_frame_width_changes_the_supplier_insert_identity_even_if_leaf_size_is_unchanged()
{
    let p = planning::stack_upper(&upper(), "upper", DoorInfill::Glass).unwrap();
    let old = buys(&p)
        .rows
        .into_iter()
        .find(|r| {
            p.hardware_item(&r.id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
        })
        .unwrap()
        .id;
    let mut s = Session::new(p);
    let mut changed = s.project().clone();
    changed.profiles[0].front_frame_width = n("3");
    s.apply(s.preview_project(changed)).unwrap();
    let new = buys(s.project())
        .rows
        .into_iter()
        .find(|r| {
            s.project()
                .hardware_item(&r.id)
                .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
        })
        .unwrap()
        .id;
    assert_ne!(old, new);
}

#[test]
fn deleting_either_box_detaches_the_remaining_stack_without_moving_its_accepted_geometry() {
    let p = planning::stack_upper(&upper(), "upper", DoorInfill::Wood).unwrap();
    let top = &p.rooms[0].runs[0].cabinets[1];
    for (remove, remain) in [(top.id.as_str(), "upper"), ("upper", top.id.as_str())] {
        let before = p.cabinet(remain).unwrap().2;
        let next = layout::delete_cabinet(&p, remove).unwrap();
        let after = next.cabinet(remain).unwrap().2;
        assert_eq!(
            (after.height, after.mount_height, after.offset),
            (before.height, before.mount_height, before.offset)
        );
        assert!(after.stack_group.is_none());
        assert!(!after.square_top_doors);
        assert!(persistence::parse_project(&serde_json::to_string(&next).unwrap()).is_ok());
    }
    let doc = persistence::cabinet_document(&p, &top.id).unwrap();
    assert!(!doc.cabinet.square_top_doors);
    assert!(!doc.cabinet.height_locked);
    assert!(doc.cabinet.stack_group.is_none());
}

#[test]
fn invalid_stack_sizing_and_orphan_documents_reject_without_panicking_or_moving_locked_partners() {
    let mut p = planning::stack_upper(&upper(), "upper", DoorInfill::Wood).unwrap();
    p.cabinet_mut("upper").unwrap().sections[0]
        .shelves
        .push(Shelf {
            id: new_id("shelf"),
            kind: ShelfKind::Adjustable,
            elevation: n("10"),
            depth: n("10"),
        });
    let mut s = Session::new(p.clone());
    let mut invalid = p.clone();
    invalid.cabinet_mut("upper").unwrap().height = Length::ZERO;
    let preview = s.preview_project(invalid);
    assert!(s.apply(preview).is_err());
    assert_eq!(*s.project(), p);
    let top_id = p.rooms[0].runs[0].cabinets[1].id.clone();
    let mut invalid = p.clone();
    invalid.cabinet_mut(&top_id).unwrap().width = n("36");
    let preview = s.preview_project(invalid);
    assert!(s.apply(preview).is_err());
    assert_eq!(*s.project(), p);
    for kind in ["orphan", "offset", "height", "orders"] {
        let mut invalid = p.clone();
        match kind {
            "orphan" => invalid.rooms[0].runs[0].cabinets.retain(|c| c.id == top_id),
            "offset" => invalid.cabinet_mut(&top_id).unwrap().offset = n("1"),
            "height" => invalid.cabinet_mut(&top_id).unwrap().height = n("20"),
            _ => invalid.cabinet_mut(&top_id).unwrap().stack_order = 0,
        }
        assert!(
            persistence::parse_project(&serde_json::to_string(&invalid).unwrap()).is_err(),
            "{kind}"
        );
    }
}

#[test]
fn square_wood_fronts_honor_the_selected_hinge_products_spacing_applicability() {
    let mut p = planning::stack_upper(&upper(), "upper", DoorInfill::Wood).unwrap();
    let top = p.rooms[0].runs[0].cabinets[1].id.clone();
    let unsupported = engine::calculate(&p);
    assert!(
        unsupported
            .issues
            .iter()
            .any(|i| i.entity_id == top && i.field == "hinges_per_door")
    );
    assert!(
        unsupported
            .parts
            .iter()
            .filter(|part| part.cabinet_id == top && part.role.starts_with("front-"))
            .all(|part| !part.ready)
    );
    assert!(
        unsupported
            .parts
            .iter()
            .filter(|part| part.cabinet_id == top)
            .flat_map(|part| &part.machining)
            .all(|m| !m.kind.starts_with("hinge_"))
    );
    let hinge = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap();
    hinge.source = "Test-only verified square-door fixture, not production product approval".into();
    hinge
        .hinge
        .as_mut()
        .unwrap()
        .require_spacing_wider_than_door = false;
    let supported = engine::calculate(&p);
    assert!(
        !supported
            .issues
            .iter()
            .any(|i| i.entity_id == top && i.field == "hinges_per_door")
    );
    assert!(
        supported
            .parts
            .iter()
            .filter(|part| part.cabinet_id == top && part.role.starts_with("front-"))
            .all(|part| part.ready)
    );
    assert_eq!(
        supported
            .hardware
            .iter()
            .filter(|h| h.cabinet_id == top && h.purpose == "door hinges" && h.ready)
            .map(|h| h.quantity)
            .sum::<u32>(),
        4
    );
    p.hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Hinge)
        .unwrap()
        .source
        .clear();
    assert!(
        engine::calculate(&p)
            .issues
            .iter()
            .any(|i| i.entity_id == top && i.field == "hinges_per_door")
    );
}
