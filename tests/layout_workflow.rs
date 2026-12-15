use sawdraft::{defaults, engine, layout, measure::Length, model::*};
const Z: Length = Length::ZERO;
fn inches(n: i64) -> Length {
    Length::whole(n)
}
fn project(length: i64) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Measured run", RunKind::Wall);
    r.length = inches(length);
    r.fitting_allowance = Z;
    p.rooms[0].runs.push(r);
    p
}
fn cabinet(p: &mut Project, kind: CabinetKind, x: Length, width: Length) -> String {
    let mut c = Cabinet::preset(kind, "Cabinet");
    c.offset = x;
    c.width = width;
    let id = c.id.clone();
    p.rooms[0].runs[0].cabinets.push(c);
    id
}
fn opening(p: &mut Project, x: i64, width: i64, height: i64, kind: ApplianceKind) -> String {
    let o = ApplianceOpening {
        id: new_id("opening"),
        name: "Reserved appliance".into(),
        kind,
        row: 0,
        offset: inches(x),
        width: inches(width),
        depth: inches(30),
        mount_height: Z,
        height: inches(height),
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
    };
    let id = o.id.clone();
    p.rooms[0].runs[0].appliance_openings.push(o);
    id
}
fn errors(p: &Project) -> Vec<Issue> {
    layout::conflicts(p, &p.rooms[0].runs[0].id)
        .into_iter()
        .filter(|e| e.severity == Severity::Error)
        .collect()
}
#[test]
fn gaps_union_each_vertical_band_without_double_counting() {
    let mut p = project(120);
    cabinet(&mut p, CabinetKind::Base, Z, inches(30));
    cabinet(&mut p, CabinetKind::Upper, Z, inches(30));
    opening(&mut p, 60, 36, 72, ApplianceKind::Refrigerator);
    let id = &p.rooms[0].runs[0].id;
    let at_floor = layout::gaps(&p, id, 0, Z, inches(36));
    assert_eq!(
        at_floor
            .iter()
            .map(|g| (g.start, g.end))
            .collect::<Vec<_>>(),
        vec![(inches(30), inches(60)), (inches(96), inches(120))]
    );
    let high = layout::gaps(&p, id, 0, inches(72), inches(36));
    assert_eq!(
        high.iter().map(|g| (g.start, g.end)).collect::<Vec<_>>(),
        vec![(inches(30), inches(120))]
    );
    assert!(errors(&p).is_empty());
}
#[test]
fn delete_leaves_exact_gap_and_only_removes_its_independent_base() {
    let mut p = project(120);
    let a = cabinet(&mut p, CabinetKind::Base, Z, inches(30));
    let b = cabinet(&mut p, CabinetKind::Base, inches(30), inches(30));
    let c = cabinet(&mut p, CabinetKind::Base, inches(60), inches(30));
    layout::materialize_platforms(&mut p);
    let original = p.clone();
    let next = layout::delete_cabinet(&p, &b).unwrap();
    assert_eq!(p, original);
    assert_eq!(p.cabinet(&a).unwrap().2, next.cabinet(&a).unwrap().2);
    assert_eq!(next.cabinet(&c).unwrap().2.offset, inches(60));
    let spans = next.rooms[0].runs[0].platform_spans.as_ref().unwrap();
    assert_eq!(spans.len(), 2);
    assert!(
        spans
            .iter()
            .all(|s| s.members.len() == 1 && s.part_prefix == s.members[0])
    );
    assert!(spans.iter().all(|s| !s.members.contains(&b)));
    assert!(
        layout::gaps(&next, &next.rooms[0].runs[0].id, 0, Z, inches(36))
            .iter()
            .any(|g| g.start == inches(30) && g.end == inches(60))
    );
    assert!(
        engine::calculate(&next)
            .parts
            .iter()
            .all(|part| part.cabinet_id != b)
    );
}
#[test]
fn move_rejects_bounds_reserves_overlap_and_locks_without_mutation() {
    let mut p = project(100);
    let id = cabinet(&mut p, CabinetKind::Base, Z, inches(24));
    cabinet(&mut p, CabinetKind::Base, inches(24), inches(24));
    opening(&mut p, 60, 30, 36, ApplianceKind::Range);
    let before = p.clone();
    for x in [inches(-1), inches(1), inches(59), inches(90)] {
        assert!(layout::move_cabinet(&p, &id, x).is_err());
    }
    assert_eq!(p, before);
    p.cabinet_mut(&id).unwrap().position_locked = true;
    assert!(layout::move_cabinet(&p, &id, inches(48)).is_err());
    let mut invalid = p.clone();
    invalid.cabinet_mut(&id).unwrap().position_locked = false;
    invalid.cabinet_mut(&id).unwrap().offset = inches(-2);
    assert!(layout::move_cabinet(&invalid, &id, inches(-3)).is_err());
}
#[test]
fn fit_respects_fixed_appliance_and_exact_fractional_limits() {
    let mut p = project(100);
    let a = cabinet(&mut p, CabinetKind::Base, Z, inches(24));
    let b = cabinet(&mut p, CabinetKind::Base, inches(60), inches(24));
    for id in [&a, &b] {
        p.cabinet_mut(id).unwrap().width_locked = false;
    }
    opening(&mut p, 30, 30, 36, ApplianceKind::Range);
    p.rooms[0].runs[0].fitting_allowance = Length::inch(1, 3);
    let before = p.clone();
    let next = layout::fit_run(&p, &p.rooms[0].runs[0].id).unwrap();
    assert_eq!(next.cabinet(&a).unwrap().2.width, inches(30));
    assert_eq!(next.cabinet(&b).unwrap().2.offset, inches(60));
    assert_eq!(
        next.cabinet(&b).unwrap().2.width,
        inches(40) - Length::inch(1, 3)
    );
    assert_eq!(p, before);
    assert!(errors(&next).is_empty());
    p.cabinet_mut(&a).unwrap().min_width = inches(31);
    assert!(layout::fit_run(&p, &p.rooms[0].runs[0].id).is_err());
}
#[test]
fn snap_and_alignment_use_other_band_guides_and_preserve_locks() {
    let mut p = project(100);
    let base = cabinet(&mut p, CabinetKind::Base, inches(30), inches(36));
    let upper = cabinet(&mut p, CabinetKind::Upper, inches(1), inches(24));
    let next = layout::align_cabinet(&p, &upper, &base, Alignment::Center).unwrap();
    assert_eq!(next.cabinet(&upper).unwrap().2.offset, inches(36));
    let (offset, guide) = layout::snap_offset(
        &p,
        &upper,
        inches(30) + Length::inch(1, 16),
        Length::inch(1, 8),
    );
    assert_eq!(offset, inches(30));
    assert!(guide.is_some());
    p.cabinet_mut(&upper).unwrap().position_locked = true;
    assert!(layout::align_cabinet(&p, &upper, &base, Alignment::Left).is_err());
}
#[test]
fn gap_suggestions_are_explicit_and_stale_gaps_rejected() {
    let mut p = project(90);
    let old = cabinet(&mut p, CabinetKind::Base, Z, inches(24));
    opening(&mut p, 60, 30, 36, ApplianceKind::Range);
    let r = &p.rooms[0].runs[0].id;
    let gap = layout::gaps(&p, r, 0, Z, inches(36))[0].clone();
    let next = layout::suggest_gap(&p, &gap, false).unwrap();
    assert_eq!(next.cabinet(&old).unwrap().2, p.cabinet(&old).unwrap().2);
    assert_eq!(p.rooms[0].runs[0].cabinets.len(), 1);
    assert_eq!(next.rooms[0].runs[0].cabinets.len(), 2);
    assert!(errors(&next).is_empty());
    assert!(layout::suggest_gap(&next, &gap, true).is_err());
}
#[test]
fn close_gap_is_explicit_and_preserves_reservations() {
    let mut p = project(100);
    cabinet(&mut p, CabinetKind::Base, Z, inches(24));
    let b = cabinet(&mut p, CabinetKind::Base, inches(36), inches(24));
    opening(&mut p, 72, 24, 36, ApplianceKind::Dishwasher);
    let gap = layout::gaps(&p, &p.rooms[0].runs[0].id, 0, Z, inches(36))[0].clone();
    let next = layout::close_gap(&p, &gap).unwrap();
    assert_eq!(next.cabinet(&b).unwrap().2.offset, inches(24));
    assert_eq!(
        next.rooms[0].runs[0].appliance_openings,
        p.rooms[0].runs[0].appliance_openings
    );
    p.cabinet_mut(&b).unwrap().position_locked = true;
    assert!(layout::close_gap(&p, &gap).is_err());
}
#[test]
fn refrigerator_uses_opening_top_and_manual_width_depth_with_locks() {
    let mut p = project(100);
    let fridge = opening(&mut p, 12, 36, 72, ApplianceKind::Refrigerator);
    p = layout::add_fridge_upper(&p, &fridge).unwrap();
    let id = p.rooms[0].runs[0].cabinets[0].id.clone();
    let c = p.cabinet_mut(&id).unwrap();
    c.width = inches(30);
    c.depth = inches(24);
    c.above_appliance.as_mut().unwrap().alignment = Alignment::Center;
    let r_id = p.rooms[0].runs[0].id.clone();
    layout::update_linked_uppers(&mut p, &r_id).unwrap();
    let c = p.cabinet(&id).unwrap().2;
    assert_eq!(
        (c.offset, c.mount_height, c.height, c.depth),
        (inches(15), inches(72), inches(36), inches(24))
    );
    p.cabinet_mut(&id).unwrap().height_locked = true;
    p.rooms[0].ceiling = inches(100);
    let before = p.clone();
    assert!(layout::update_linked_uppers(&mut p, &r_id).is_err());
    assert_eq!(p, before);
}
#[test]
fn built_in_modules_remain_stacked_across_resize_and_structure_edits() {
    let mut p = project(100);
    let r_id = p.rooms[0].runs[0].id.clone();
    p = layout::add_built_in(&p, &r_id).unwrap();
    let group = p.rooms[0].runs[0].built_ins[0].id.clone();
    assert_eq!(p.rooms[0].runs[0].cabinets.len(), 2);
    assert!(
        p.rooms[0].runs[0]
            .cabinets
            .iter()
            .all(|c| c.height < inches(96))
    );
    assert!(errors(&p).is_empty());
    let upper = p.rooms[0].runs[0].cabinets[1].id.clone();
    p.cabinet_mut(&upper).unwrap().sections[0]
        .shelves
        .push(Shelf {
            id: new_id("shelf"),
            kind: ShelfKind::Adjustable,
            elevation: inches(12),
            depth: inches(12),
        });
    p.rooms[0].runs[0].built_ins[0].base_height = inches(6);
    for ceiling in [120, 102, 108] {
        p.rooms[0].ceiling = inches(ceiling);
        p = layout::resize_built_in(&p, &group).unwrap();
        assert!(errors(&p).is_empty());
        let r = &p.rooms[0].runs[0];
        let a = &r.cabinets[0];
        let b = p.cabinet(&upper).unwrap().2;
        assert_eq!(a.height, b.mount_height);
        assert_eq!(b.mount_height + b.height, inches(ceiling - 3));
        assert!(
            b.sections[0]
                .shelves
                .iter()
                .all(|s| s.elevation > Z && s.elevation < b.height)
        );
    }
    p = layout::add_built_in_column(&p, &group).unwrap();
    assert_eq!(p.rooms[0].runs[0].built_ins[0].columns.len(), 2);
    assert!(
        p.rooms[0].runs[0]
            .cabinets
            .iter()
            .all(|c| c.width == inches(24))
    );
    p = layout::split_built_in_module(&p, &group, &upper).unwrap();
    assert_eq!(p.rooms[0].runs[0].built_ins[0].columns[0].modules.len(), 3);
    assert!(errors(&p).is_empty());
    p = layout::remove_built_in_module(&p, &group, &upper).unwrap();
    assert!(errors(&p).is_empty());
}
#[test]
fn custom_platforms_keep_identity_but_cannot_cover_empty_appliance_space() {
    let mut p = project(100);
    let id = cabinet(&mut p, CabinetKind::Base, Z, inches(24));
    opening(&mut p, 30, 24, 36, ApplianceKind::Dishwasher);
    layout::materialize_platforms(&mut p);
    let span = &mut p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0];
    span.width = inches(20);
    let before = span.clone();
    layout::materialize_platforms(&mut p);
    assert_eq!(
        p.rooms[0].runs[0].platform_spans.as_ref().unwrap()[0],
        before
    );
    p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0].width = inches(40);
    assert!(
        errors(&p)
            .iter()
            .any(|e| e.entity_id == id && e.message.contains("platform overlaps an appliance"))
    );
}
#[test]
fn appliance_evidence_is_provisional_and_impossible_clearances_are_errors() {
    let mut p = project(100);
    opening(&mut p, 24, 30, 36, ApplianceKind::Range);
    let r_id = p.rooms[0].runs[0].id.clone();
    assert!(
        layout::conflicts(&p, &r_id)
            .iter()
            .any(|e| e.severity == Severity::Provisional)
    );
    assert!(errors(&p).is_empty());
    let o = &mut p.rooms[0].runs[0].appliance_openings[0];
    o.body_width = Some(inches(30));
    o.clearance_left = Some(Length::inch(1, 8));
    assert!(
        errors(&p)
            .iter()
            .any(|e| e.message.contains("clearances exceed"))
    );
}

#[test]
fn fit_uses_its_wall_length_without_requiring_a_room_position() {
    let mut p = project(120);
    p.rooms[0].width = inches(120);
    for offset in [0, 30, 60] {
        cabinet(&mut p, CabinetKind::Base, inches(offset), inches(30));
    }
    let run = p.rooms[0].runs[0].id.clone();
    let gap = layout::gaps(&p, &run, 0, Z, inches(35)).pop().unwrap();
    let mut c = Cabinet::preset(CabinetKind::Base, "Last cabinet");
    c.offset = inches(90);
    c.width = inches(30);
    let before = p.clone();
    let origin = p.rooms[0].runs[0].x;
    let fitted = layout::fit_cabinet_to_gap(&p, &gap, &c).unwrap();
    assert_eq!((fitted.offset, fitted.width), (inches(90), inches(30)));
    assert_eq!(p.rooms[0].runs[0].x, origin);
    assert_eq!(p, before, "Fit preview must not alter the saved wall");
    let next = layout::place_in_gap(&p, &gap, &layout::GapItem::cabinet(fitted)).unwrap();
    assert!(
        !engine::calculate(&next)
            .issues
            .iter()
            .any(|i| i.field == "placement")
    );
}

#[test]
fn local_wall_bounds_include_installed_panels_at_every_saved_rotation() {
    for (rotation, x, y) in [(0, 0, 12), (90, 48, 0), (180, 120, 48), (270, 12, 120)] {
        let mut p = project(120);
        p.rooms[0].width = inches(120);
        p.rooms[0].depth = inches(120);
        let r = &mut p.rooms[0].runs[0];
        r.x = inches(x);
        r.y = inches(y);
        r.rotation = rotation;
        let id = cabinet(&mut p, CabinetKind::Base, Z, inches(120));
        assert!(
            !errors(&p).iter().any(|i| i.entity_id == id),
            "rotation {rotation}: {:?}",
            errors(&p)
        );
        // An applied side panel extends past this wall end in every transform.
        p.cabinet_mut(&id).unwrap().surfaces.right = Surface::PlainPanel;
        assert!(
            errors(&p)
                .iter()
                .any(|i| i.entity_id == id && i.message.contains("beyond this wall"))
        );
    }
}
