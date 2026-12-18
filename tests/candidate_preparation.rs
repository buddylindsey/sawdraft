use sawdraft::{
    application::{ChangePreview, Session},
    bookcase, crown, cutting, defaults, estimate, layout,
    measure::Length,
    model::*,
    planning,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].ceiling = n("108");
    p.rooms[0].width = n("360");
    let mut r = Run::new("Mixed wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("240");
    r.fitting_allowance = Length::ZERO;
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper");
    upper.id = "upper".into();
    upper.height = n("54");
    upper.mount_height = n("54");
    upper.width = n("36");
    r.cabinets.push(upper);
    let mut base = Cabinet::preset(CabinetKind::Base, "Bookcase base");
    base.id = "base".into();
    base.width = n("36");
    base.height = n("35");
    base.offset = n("60");
    r.cabinets.push(base);
    r.external_top_thickness = n("1");
    p.rooms[0].runs = vec![r];
    let (p, _) = bookcase::add(&p, "wall", 0, n("60"), n("36"), Some("base")).unwrap();
    let p = layout::add_built_in(&p, "wall").unwrap();
    layout::add_built_in(&p, "wall").unwrap()
}
fn assert_same_outputs(a: &Project, da: &Design, b: &Project, db: &Design) {
    assert_eq!(a, b, "raw prepared candidates differ");
    assert_eq!(
        serde_json::to_value(da).unwrap(),
        serde_json::to_value(db).unwrap()
    );
    let ca = cutting::optimize(a, da);
    let cb = cutting::optimize(b, db);
    assert_eq!(
        serde_json::to_value(&ca).unwrap(),
        serde_json::to_value(&cb).unwrap()
    );
    assert_eq!(
        serde_json::to_value(estimate::estimate(a, da, &ca)).unwrap(),
        serde_json::to_value(estimate::estimate(b, db, &cb)).unwrap()
    );
}
fn assert_same_previews(a: &ChangePreview, b: &ChangePreview) {
    assert_same_outputs(a.project(), a.design(), b.project(), b.design());
}
#[test]
fn raw_candidate_comparison_rejects_a_width_that_session_construction_would_repair() {
    let original = fixture();
    let mut changed = original.clone();
    let case_id = changed.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap()
        .id
        .clone();
    let cabinet = changed.cabinet_mut(&case_id).unwrap();
    cabinet.width = cabinet.width - n("1");
    assert_ne!(original, changed);

    // Only the valid fixture is opened. The candidate under test is passed to the
    // comparison as-is, so its dependent width cannot be normalized away first.
    let source = Session::new(original.clone());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_same_outputs(&original, source.design(), &changed, source.design());
        }))
        .is_err()
    );
}
#[test]
fn mixed_bookcase_and_ordinary_groups_prepare_idempotently_and_keep_no_op_revision() {
    let mut session = Session::new(fixture());
    let before = session.project().clone();
    let first = session.preview_project(before.clone());
    let second = session.preview_project(first.project().clone());
    assert_eq!(first.project(), second.project());
    assert_same_previews(&first, &second);
    assert_eq!(first.project(), &before);
    session.apply(second).unwrap();
    assert_eq!(session.project(), &before);
    let case = session.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap();
    assert_eq!(case.mount_height, n("36"));
    let g = bookcase::group(session.project(), &case.id).unwrap().2;
    assert_eq!(g.height, n("108"));
}
#[test]
fn contextual_crown_and_direct_draft_share_preparation_for_plain_and_square_uppers() {
    for square in [false, true] {
        let mut p = fixture();
        if square {
            p = planning::stack_upper(&p, "upper", DoorInfill::Wood).unwrap();
        }
        let session = Session::new(p);
        let owner = crown::owner(session.project(), "upper").unwrap();
        let spec = Some(CrownSpec::planning(CrownStyle::SquareStepped));
        let contextual = crown::configure(session.project(), "upper", spec.clone()).unwrap();
        let mut draft = session.project().clone();
        draft.cabinet_mut(&owner.id).unwrap().crown = spec;
        let a = session.preview_project(contextual);
        let b = session.preview_project(draft);
        assert_same_previews(&a, &b);
        assert!(a.blocking_errors().is_empty());
        let again = session.preview_project(a.project().clone());
        assert_eq!(a.project(), again.project());
        if !square {
            assert_eq!(a.project().cabinet("upper").unwrap().2.height, n("50"));
        }
        let without = crown::configure(a.project(), "upper", None).unwrap();
        assert_eq!(without.cabinet("upper").unwrap().2.crown, None);
    }
}
#[test]
fn base_width_countertop_and_ceiling_crown_inputs_prepare_from_the_raw_candidate() {
    let session = Session::new(fixture());
    let original = session.project();
    let linked_id = original.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap()
        .id
        .clone();
    let member_ids = bookcase::group(original, &linked_id)
        .unwrap()
        .2
        .columns
        .iter()
        .flat_map(|column| column.modules.iter().cloned())
        .collect::<Vec<_>>();
    let shelf_ids = bookcase::shelves(original, &linked_id)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect::<Vec<_>>();
    let ordinary_group_ids = original.rooms[0].runs[0]
        .built_ins
        .iter()
        .filter(|group| {
            !group
                .columns
                .iter()
                .flat_map(|column| &column.modules)
                .any(|id| {
                    original
                        .cabinet(id)
                        .is_some_and(|(_, _, cabinet)| cabinet.bookcase.is_some())
                })
        })
        .map(|group| group.id.clone())
        .collect::<Vec<_>>();

    let mut candidate = original.clone();
    candidate.cabinet_mut("base").unwrap().width = n("42");
    candidate.rooms[0].runs[0].external_top_thickness = n("1 1/2");
    candidate.rooms[0].runs[0].ceiling_override = Some(n("96"));
    candidate.cabinet_mut("upper").unwrap().crown =
        Some(CrownSpec::planning(CrownStyle::SquareStepped));
    let prepared = session.preview_project(candidate);
    let run = &prepared.project().rooms[0].runs[0];
    let linked = run.cabinets.iter().find(|c| c.id == linked_id).unwrap();
    let group = bookcase::group(prepared.project(), &linked_id).unwrap().2;
    let upper = prepared.project().cabinet("upper").unwrap().2;

    assert_eq!(
        run.effective_ceiling(run.ceiling_override.unwrap()),
        n("96")
    );
    assert_eq!(run.external_top_thickness, n("1 1/2"));
    assert_eq!(linked.width, n("42"));
    assert_eq!(linked.mount_height, n("36 1/2"));
    assert_eq!(group.base_height, n("36 1/2"));
    assert_eq!(group.height, n("96"));
    for id in &ordinary_group_ids {
        let ordinary = run.built_ins.iter().find(|group| &group.id == id).unwrap();
        assert_eq!(ordinary.height, n("96"));
        assert!(ordinary.auto_height);
    }
    assert_eq!(
        run.built_ins
            .iter()
            .filter(|group| ordinary_group_ids.contains(&group.id))
            .map(|group| group.id.clone())
            .collect::<Vec<_>>(),
        ordinary_group_ids
    );
    assert_eq!(
        group
            .columns
            .iter()
            .flat_map(|column| column.modules.iter().cloned())
            .collect::<Vec<_>>(),
        member_ids
    );
    assert_eq!(
        bookcase::shelves(prepared.project(), &linked_id)
            .into_iter()
            .map(|(id, _, _)| id)
            .collect::<Vec<_>>(),
        shelf_ids
    );
    assert_eq!(upper.crown.as_ref().unwrap().height, n("4"));
    assert_eq!(upper.mount_height, n("54"));
    assert_eq!(upper.height, n("38"));
    assert_eq!(
        upper.mount_height + upper.height + upper.crown.as_ref().unwrap().height,
        n("96")
    );
    assert_eq!(
        upper.crown.as_ref().unwrap().style,
        CrownStyle::SquareStepped
    );
    let prepared_again = session.preview_project(prepared.project().clone());
    assert_eq!(prepared.project(), prepared_again.project());
    assert_same_previews(&prepared, &prepared_again);
}
#[test]
fn locked_failure_is_atomic_and_lower_base_delete_cleans_dependent_references() {
    let mut p = fixture();
    p.cabinet_mut("upper").unwrap().height_locked = true;
    let session = Session::new(p);
    let before = session.project().clone();
    assert!(
        crown::configure(
            &before,
            "upper",
            Some(CrownSpec::planning(CrownStyle::SoftCove))
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
    let dependent = before.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap()
        .id
        .clone();
    let next = layout::delete_cabinet(&before, "base").unwrap();
    assert!(next.cabinet(&dependent).is_none());
    assert!(
        next.rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .all(|s| s.members.iter().all(|id| next.cabinet(id).is_some()))
    );
    assert_eq!(session.project(), &before);
}
