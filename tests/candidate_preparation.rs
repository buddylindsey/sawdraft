use cabinet_designer::{
    application::Session, bookcase, crown, cutting, defaults, estimate, layout, measure::Length,
    model::*, planning,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::empty_project();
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
fn assert_same_outputs(a: &Project, b: &Project) {
    let a = Session::new(a.clone());
    let b = Session::new(b.clone());
    assert_eq!(a.project(), b.project());
    assert_eq!(
        serde_json::to_value(a.design()).unwrap(),
        serde_json::to_value(b.design()).unwrap()
    );
    let ca = cutting::optimize(a.project(), a.design());
    let cb = cutting::optimize(b.project(), b.design());
    assert_eq!(
        serde_json::to_value(&ca).unwrap(),
        serde_json::to_value(&cb).unwrap()
    );
    assert_eq!(
        serde_json::to_value(estimate::estimate(a.project(), a.design(), &ca)).unwrap(),
        serde_json::to_value(estimate::estimate(b.project(), b.design(), &cb)).unwrap()
    );
}
#[test]
fn mixed_bookcase_and_ordinary_groups_prepare_idempotently_and_keep_no_op_revision() {
    let mut session = Session::new(fixture());
    let before = session.project().clone();
    let first = session.preview_project(before.clone());
    let second = session.preview_project(first.project().clone());
    assert_eq!(first.project(), second.project());
    assert_same_outputs(first.project(), second.project());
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
        assert_same_outputs(a.project(), b.project());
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
