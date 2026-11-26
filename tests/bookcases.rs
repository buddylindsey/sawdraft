use cabinet_designer::{
    application::{Session, calculate_safely},
    bookcase, defaults, layout,
    measure::Length,
    model::*,
};
fn n(v: &str) -> Length {
    v.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::empty_project();
    p.rooms[0].ceiling = n("108");
    p.rooms[0].width = n("240");
    p.rooms[0].depth = n("180");
    let mut r = Run::new("Library wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("180");
    r.fitting_allowance = Length::ZERO;
    r.external_top_thickness = n("1");
    r.platform.height = n("4");
    let mut c = Cabinet::preset(CabinetKind::Base, "Office base");
    c.id = "base".into();
    c.height = n("35");
    c.width = n("36");
    c.depth = n("24");
    c.offset = Length::ZERO;
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn linked_108_and_96_inch_ceiling_examples_and_custom_height_follow_real_base_top() {
    let p = fixture();
    let (p, id) = bookcase::add(&p, "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let (_, _, g, root) = bookcase::group(&p, &id).unwrap();
    assert_eq!(g.base_height, n("36"));
    assert_eq!(root.mount_height, n("36"));
    assert_eq!(root.height, n("72"));
    assert_eq!(g.height, n("108"));
    assert_eq!(bookcase::shelves(&p, &id).len(), 4);
    let mut session = Session::new(p);
    let mut next = session.project().clone();
    next.rooms[0].runs[0].ceiling_override = Some(n("96"));
    let preview = session.preview_project(next);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    session.apply(preview).unwrap();
    let (_, _, g, c) = bookcase::group(session.project(), &id).unwrap();
    assert_eq!(g.height, n("96"));
    assert_eq!(c.height, n("60"));
    let custom = bookcase::configure(
        session.project(),
        &id,
        n("36"),
        n("12"),
        Some(n("48")),
        Some("base".into()),
        true,
    )
    .unwrap();
    let mut s = Session::new(custom);
    let mut next = s.project().clone();
    next.cabinet_mut("base").unwrap().height = n("36");
    let v = s.preview_project(next);
    assert!(v.blocking_errors().is_empty(), "{:?}", v.blocking_errors());
    s.apply(v).unwrap();
    let (_, _, g, c) = bookcase::group(s.project(), &id).unwrap();
    assert_eq!(g.base_height, n("37"));
    assert_eq!(c.height, n("48"));
    assert_eq!(g.height, n("85"));
}
#[test]
fn floor_bookcase_has_real_stock_sized_boxes_one_plinth_and_exactly_the_requested_shelves() {
    let p = fixture();
    let (p, id) = bookcase::add(&p, "wall", 0, n("60"), n("36"), None).unwrap();
    let (_, run, g, _) = bookcase::group(&p, &id).unwrap();
    assert_eq!(g.columns[0].modules.len(), 2);
    assert_eq!(g.base_height, n("4"));
    assert_eq!(g.height, n("108"));
    let design = calculate_safely(&p);
    assert!(
        !design.issues.iter().any(|i| i.severity == Severity::Error),
        "{:?}",
        design.issues
    );
    let ids = &g.columns[0].modules;
    let sides: Vec<_> = design
        .parts
        .iter()
        .filter(|p| ids.contains(&p.cabinet_id) && p.role == "case-side")
        .collect();
    assert_eq!(sides.len(), 4);
    assert!(sides.iter().all(|p| p.length <= n("95 1/2")));
    assert_eq!(
        design
            .parts
            .iter()
            .filter(|p| ids.contains(&p.cabinet_id) && p.role == "shelf")
            .count(),
        4
    );
    assert!(
        !design
            .parts
            .iter()
            .any(|p| ids.contains(&p.cabinet_id) && p.role == "fixed-shelf")
    );
    assert_eq!(
        ids.iter()
            .filter(|id| run
                .platform_spans
                .as_ref()
                .unwrap()
                .iter()
                .any(|s| s.members.contains(id)))
            .count(),
        1
    );
    let fixed = bookcase::set_shelf_count(&p, &id, 3, ShelfKind::Fixed).unwrap();
    assert_eq!(bookcase::shelves(&fixed, &id).len(), 3);
    assert_eq!(
        calculate_safely(&fixed)
            .parts
            .iter()
            .filter(|p| ids.contains(&p.cabinet_id) && p.role == "shelf")
            .count(),
        3
    );
}
#[test]
fn linked_move_width_delete_and_undo_are_atomic_and_preserve_shelf_ids() {
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let before = bookcase::shelves(&p, &id)
        .into_iter()
        .map(|s| s.0)
        .collect::<Vec<_>>();
    let moved = layout::move_or_reorder_item(&p, "base", n("48")).unwrap();
    let (_, _, g, c) = bookcase::group(&moved, &id).unwrap();
    assert_eq!(g.offset, n("48"));
    assert_eq!(c.offset, n("48"));
    let mut s = Session::new(moved);
    let mut candidate = s.project().clone();
    candidate.cabinet_mut("base").unwrap().width = n("30");
    let v = s.preview_project(candidate);
    assert!(v.blocking_errors().is_empty(), "{:?}", v.blocking_errors());
    s.apply(v).unwrap();
    assert_eq!(bookcase::group(s.project(), &id).unwrap().2.width, n("30"));
    assert_eq!(
        bookcase::shelves(s.project(), &id)
            .into_iter()
            .map(|s| s.0)
            .collect::<Vec<_>>(),
        before
    );
    let old = s.project().clone();
    let removed = layout::delete_cabinet(s.project(), "base").unwrap();
    let v = s.preview_project(removed);
    s.apply(v).unwrap();
    assert!(s.project().cabinet(&id).is_none());
    s.undo();
    let mut old = old;
    old.revision = s.project().revision;
    assert_eq!(*s.project(), old);
    let case_only = layout::delete_cabinet(s.project(), &id).unwrap();
    assert!(case_only.cabinet("base").is_some());
    assert!(case_only.cabinet(&id).is_none());
}
#[test]
fn individual_shelves_and_invalid_edits_preserve_source_and_exact_identity() {
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let sh = bookcase::shelves(&p, &id)[0].0.clone();
    let edited = bookcase::edit_shelf(&p, &id, &sh, n("10"), ShelfKind::Fixed).unwrap();
    assert!(
        bookcase::shelves(&edited, &id)
            .iter()
            .any(|(key, z, k)| key == &sh && *z == n("10") && *k == ShelfKind::Fixed)
    );
    assert!(bookcase::edit_shelf(&edited, &id, &sh, n("-1"), ShelfKind::Fixed).is_err());
    assert!(bookcase::set_shelf_count(&p, &id, 65, ShelfKind::Fixed).is_err());
    assert!(
        bookcase::configure(&p, &id, n("36"), n("25"), None, Some("base".into()), true).is_err()
    );
    let before = p.clone();
    assert!(bookcase::configure(&p, &id, n("36"), n("12"), None, Some(id.clone()), true).is_err());
    assert_eq!(p, before);
}
#[test]
fn duplicate_preserves_real_dimensions_but_renews_whole_assembly_identities() {
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let (copied, newid) = bookcase::duplicate(&p, &id).unwrap();
    let (_, _, g, root) = bookcase::group(&copied, &newid).unwrap();
    assert_ne!(id, newid);
    assert_eq!(g.width, n("36"));
    assert_eq!(root.height, n("72"));
    assert_ne!(
        root.bookcase.as_ref().unwrap().base_cabinet_id.as_deref(),
        Some("base")
    );
    assert!(!g.construction_verified);
    assert_eq!(bookcase::shelves(&copied, &newid).len(), 4);
}

#[test]
fn mixed_placements_share_a_run_and_keep_independent_custom_plinths() {
    let (p, _) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let (mut p, floor) = bookcase::add(&p, "wall", 0, n("60"), n("36"), None).unwrap();
    let spans = p.rooms[0].runs[0].platform_spans.as_mut().unwrap();
    assert_eq!(spans.len(), 2);
    let span = spans
        .iter_mut()
        .find(|s| s.members == [floor.clone()])
        .unwrap();
    span.platform.height = n("5");
    span.platform.setback = n("2");
    bookcase::normalize(&mut p, None).unwrap();
    let p = bookcase::configure(&p, &floor, n("30"), n("13"), None, None, true).unwrap();
    let (_, run, g, _) = bookcase::group(&p, &floor).unwrap();
    assert_eq!(g.base_height, n("5"));
    assert_eq!(
        run.platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.members == [floor.clone()])
            .unwrap()
            .platform
            .setback,
        n("2")
    );
    let (copy, copied) = bookcase::duplicate(&p, &floor).unwrap();
    let (_, run, group, _) = bookcase::group(&copy, &copied).unwrap();
    assert_eq!(group.base_height, n("5"));
    let span = run
        .platform_spans
        .as_ref()
        .unwrap()
        .iter()
        .find(|s| s.members == [copied.clone()])
        .unwrap();
    assert_eq!(span.platform.setback, n("2"));
    assert_ne!(
        span.id,
        p.rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.members == [floor.clone()])
            .unwrap()
            .id
    );
}

#[test]
fn splitting_respects_panel_limits_locks_and_mixed_shelf_kinds() {
    let (mut p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let first = bookcase::shelves(&p, &id)[0].clone();
    p = bookcase::edit_shelf(&p, &id, &first.0, first.1, ShelfKind::Fixed).unwrap();
    let second = bookcase::shelves(&p, &id)[1].clone();
    assert!(bookcase::edit_shelf(&p, &id, &first.0, second.1, ShelfKind::Fixed).is_err());
    p.cutting.max_panel_length = n("40");
    p.cabinet_mut(&id).unwrap().height_locked = true;
    assert!(bookcase::split(&p, &id).is_err());
    p.cabinet_mut(&id).unwrap().height_locked = false;
    let split = bookcase::split(&p, &id).unwrap();
    let (_, _, g, _) = bookcase::group(&split, &id).unwrap();
    assert_eq!(g.columns[0].modules.len(), 2);
    let shelves = bookcase::shelves(&split, &id);
    assert_eq!(shelves.len(), 4);
    assert!(
        shelves
            .iter()
            .any(|s| s.0 == first.0 && s.2 == ShelfKind::Fixed)
    );
    assert_eq!(
        shelves
            .iter()
            .filter(|s| s.2 == ShelfKind::Adjustable)
            .count(),
        3
    );
    assert!(
        calculate_safely(&split)
            .parts
            .iter()
            .filter(
                |part| g.columns[0].modules.contains(&part.cabinet_id) && part.role == "case-side"
            )
            .all(|part| part.length <= n("40"))
    );
}

#[test]
fn bookcase_parts_flow_to_cuts_buying_and_printed_elevation_without_counting_the_base_twice() {
    use cabinet_designer::{cutting, drawing, estimate};
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let design = calculate_safely(&p);
    assert!(
        design
            .parts
            .iter()
            .filter(|part| part.cabinet_id == id)
            .all(|part| !part.ready)
    );
    let p = bookcase::set_shelf_kind(&p, &id, ShelfKind::Fixed).unwrap();
    let p = bookcase::set_verification(
        &p,
        &id,
        "Test fixture only: explicit verified installation method".into(),
        true,
    )
    .unwrap();
    let d = calculate_safely(&p);
    let parts: Vec<_> = d
        .parts
        .iter()
        .filter(|part| part.cabinet_id == id)
        .collect();
    assert!(parts.iter().all(|part| part.ready), "{:?}", d.issues);
    assert_eq!(parts.iter().filter(|part| part.role == "shelf").count(), 4);
    assert_eq!(
        parts.iter().filter(|part| part.role == "case-side").count(),
        2
    );
    assert!(!parts.iter().any(|part| part.role == "platform"));
    let cuts = cutting::optimize(&p, &d);
    assert!(
        cuts.exclusions
            .iter()
            .all(|e| !parts.iter().any(|part| part.id == e.part_id)),
        "{:?}",
        cuts.exclusions
    );
    let estimated = estimate::estimate(&p, &d, &cuts);
    let expected_raw_area: f64 = d
        .parts
        .iter()
        .filter(|part| part.ready && part.material_id == "ply34")
        .map(|part| part.width.inches() * part.length.inches() * f64::from(part.quantity) / 144.)
        .sum();
    let material = estimated
        .materials
        .iter()
        .find(|m| m.material_id == "ply34")
        .unwrap();
    assert!((material.raw_square_feet - expected_raw_area).abs() < 0.00001);
    let scene = drawing::elevation_scene(&p, &d, "wall", 0, None, true);
    for (shelf, _, _) in bookcase::shelves(&p, &id) {
        assert_eq!(scene.shapes.iter().filter(|shape| matches!(shape, drawing::Shape::Rect { id: Some(id), .. } if id == &shelf)).count(), 1);
    }
}

#[test]
fn dragging_either_floor_module_swaps_the_entire_case_with_an_appliance() {
    use cabinet_designer::appliances;
    let (mut p, id) = bookcase::add(&fixture(), "wall", 0, n("60"), n("36"), None).unwrap();
    let second = bookcase::group(&p, &id).unwrap().2.columns[0].modules[1].clone();
    let mut appliance =
        appliances::preset(ApplianceKind::Dishwasher, &p.rooms[0].runs[0], 0, n("96"));
    appliance.id = "dishwasher".into();
    p.rooms[0].runs[0].appliance_openings.push(appliance);
    let moved = layout::move_or_reorder_item(&p, &second, n("96")).unwrap();
    let (_, run, g, _) = bookcase::group(&moved, &id).unwrap();
    assert_eq!(g.offset, n("84"));
    assert!(
        g.columns[0]
            .modules
            .iter()
            .all(|id| moved.cabinet(id).unwrap().2.offset == n("84"))
    );
    assert_eq!(run.appliance_openings[0].offset, n("60"));
    assert_eq!(
        run.platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.members == [id.clone()])
            .unwrap()
            .offset,
        n("84")
    );
    let mut locked = p.clone();
    locked.cabinet_mut(&second).unwrap().position_locked = true;
    assert!(layout::move_or_reorder_item(&locked, &id, n("96")).is_err());
}

#[test]
fn cut_shelf_changes_record_physical_impacts_and_retain_the_original_work() {
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let p = bookcase::set_shelf_kind(&p, &id, ShelfKind::Fixed).unwrap();
    let p =
        bookcase::set_verification(&p, &id, "Test installation fixture only".into(), true).unwrap();
    let mut session = Session::new(p);
    let shelf = session
        .design()
        .parts
        .iter()
        .find(|part| part.cabinet_id == id && part.role == "shelf")
        .unwrap()
        .id
        .clone();
    session.mark_progress(&shelf, BuildState::Cut).unwrap();
    let changed = bookcase::configure(
        session.project(),
        &id,
        n("30"),
        n("12"),
        None,
        Some("base".into()),
        false,
    )
    .unwrap();
    let preview = session.preview_project(changed);
    assert!(
        preview
            .impacts()
            .iter()
            .any(|impact| impact.part_id == shelf)
    );
    let original = session.project().progress[&shelf].clone();
    session.apply(preview).unwrap();
    assert_eq!(session.project().progress[&shelf], original);
    assert!(!session.project().build_history.is_empty());
    assert!(session.undo());
    assert_eq!(session.project().progress[&shelf], original);
}

#[test]
fn count_edits_preserve_existing_shelf_support_choices() {
    let (p, id) = bookcase::add(&fixture(), "wall", 0, n("0"), n("36"), Some("base")).unwrap();
    let first = bookcase::shelves(&p, &id)[0].clone();
    let p = bookcase::edit_shelf(&p, &id, &first.0, first.1, ShelfKind::Fixed).unwrap();
    let p = bookcase::set_shelf_count(&p, &id, 5, ShelfKind::Adjustable).unwrap();
    let values = bookcase::shelves(&p, &id);
    assert_eq!(values.len(), 5);
    assert_eq!(values.iter().filter(|s| s.2 == ShelfKind::Fixed).count(), 1);
    assert!(
        values
            .iter()
            .any(|s| s.0 == first.0 && s.2 == ShelfKind::Fixed)
    );
}

#[test]
fn shelf_and_edging_cut_progress_follow_cross_box_moves_and_even_spacing() {
    use cabinet_designer::application::{part_fingerprint, scoped_export};
    let (mut p, id) = bookcase::add(&fixture(), "wall", 0, n("60"), n("36"), None).unwrap();
    let mut edge = p.material("ply34").unwrap().clone();
    edge.id = "test-edge".into();
    edge.kind = MaterialKind::Edging;
    edge.thickness = n("1/32");
    edge.rough_thickness = edge.thickness;
    p.materials.push(edge);
    p.profiles[0].edge_material = Some("test-edge".into());
    let p = bookcase::set_shelf_kind(&p, &id, ShelfKind::Fixed).unwrap();
    let p =
        bookcase::set_verification(&p, &id, "Test-only installation fixture".into(), true).unwrap();
    let shelf = bookcase::shelves(&p, &id)[0].0.clone();
    let mut session = Session::new(p);
    let physical = session
        .design()
        .parts
        .iter()
        .find(|part| part.cabinet_id == id && part.role == "shelf" && part.id.contains(&shelf))
        .unwrap()
        .clone();
    let edge_id = format!("{}/front-edge", physical.id);
    let edging = session
        .design()
        .parts
        .iter()
        .find(|part| part.id == edge_id)
        .unwrap()
        .clone();
    session
        .mark_progress(&physical.id, BuildState::Cut)
        .unwrap();
    session.mark_progress(&edge_id, BuildState::Cut).unwrap();
    let records = session.project().progress.clone();
    let moved =
        bookcase::edit_shelf(session.project(), &id, &shelf, n("60"), ShelfKind::Fixed).unwrap();
    session.apply(session.preview_project(moved)).unwrap();
    let after = session
        .design()
        .parts
        .iter()
        .find(|part| part.id == physical.id)
        .unwrap();
    assert_ne!(after.cabinet_id, id);
    assert_eq!(part_fingerprint(after), part_fingerprint(&physical));
    assert_eq!(
        part_fingerprint(
            session
                .design()
                .parts
                .iter()
                .find(|part| part.id == edge_id)
                .unwrap()
        ),
        part_fingerprint(&edging)
    );
    assert_eq!(session.project().progress, records);
    let owner = after.cabinet_id.clone();
    let (_, subset) =
        scoped_export(session.project(), session.design(), "cabinet", &owner).unwrap();
    assert!(subset.parts.iter().any(|part| part.id == physical.id));
    let (_, old_subset) =
        scoped_export(session.project(), session.design(), "cabinet", &id).unwrap();
    assert!(!old_subset.parts.iter().any(|part| part.id == physical.id));
    let even = bookcase::space_evenly(session.project(), &id).unwrap();
    session.apply(session.preview_project(even)).unwrap();
    assert_eq!(session.project().progress, records);
    assert!(
        session
            .design()
            .parts
            .iter()
            .any(|part| part.id == physical.id)
    );
    assert!(session.design().parts.iter().any(|part| part.id == edge_id));
}
