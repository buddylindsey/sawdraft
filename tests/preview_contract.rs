use cabinet_designer::{application::Session, defaults, measure::Length, model::*, persistence};
fn session() -> Session {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = Length::whole(120);
    let mut c = Cabinet::preset(CabinetKind::Base, "Base");
    c.id = "base".into();
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    Session::new(p)
}
fn resized(s: &Session, width: i64) -> Project {
    let mut p = s.project().clone();
    p.cabinet_mut("base").unwrap().width = Length::whole(width);
    p
}
#[test]
fn stale_preview_rejection_is_atomic_and_a_fresh_review_can_apply() {
    let mut s = session();
    let first = s.preview_project(resized(&s, 30));
    let stale = s.preview_project(resized(&s, 40));
    s.apply(first).unwrap();
    let accepted = s.project().clone();
    let dirty = s.dirty;
    assert!(
        s.validate_change(&stale)
            .unwrap_err()
            .contains("out of date")
    );
    for _ in 0..2 {
        assert!(s.apply(stale.clone()).is_err());
        assert_eq!(s.project(), &accepted);
        assert_eq!(s.dirty, dirty);
    }
    let fresh = s.preview_project(resized(&s, 40));
    s.apply(fresh).unwrap();
    assert_eq!(
        s.project().cabinet("base").unwrap().2.width,
        Length::whole(40)
    );
    assert!(s.undo());
    assert_eq!(
        s.project().cabinet("base").unwrap().2.width,
        Length::whole(30)
    );
}
#[test]
fn work_recorded_after_review_requires_new_impacts_and_survives_rejection() {
    let mut s = session();
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| p.role.contains("bottom") && !p.role.contains("drawer") && p.ready)
        .unwrap()
        .clone();
    let draft = resized(&s, 40);
    let stale = s.preview_project(draft.clone());
    assert!(stale.impacts().is_empty());
    s.record_part_quantities(&part.id, 1, 0).unwrap();
    let accepted = s.project().clone();
    assert!(s.apply(stale).is_err());
    assert_eq!(s.project(), &accepted);
    let fresh = s.preview_project(draft);
    let impact = fresh
        .impacts()
        .iter()
        .find(|i| i.part_id == part.id)
        .unwrap();
    assert_eq!(impact.before, part);
    s.apply(fresh).unwrap();
    assert_eq!(s.project().progress, accepted.progress);
    assert!(s.undo());
    assert_eq!(s.project().progress, accepted.progress);
}
#[test]
fn undo_redo_handoff_and_matching_file_replacement_invalidate_reviews() {
    let mut s = session();
    s.apply(s.preview_project(resized(&s, 30))).unwrap();
    let old = s.preview_project(resized(&s, 40));
    s.undo();
    assert!(s.validate_change(&old).is_err());
    let old = s.preview_project(resized(&s, 40));
    s.redo();
    assert!(s.validate_change(&old).is_err());
    let old = s.preview_project(resized(&s, 40));
    let cuts = cabinet_designer::cutting::optimize(s.project(), s.design());
    let estimate = cabinet_designer::estimate::estimate(s.project(), s.design(), &cuts);
    let buying = cabinet_designer::project_work::procurement(
        s.project(),
        s.design(),
        &cuts,
        &estimate,
        &s.project().id,
    );
    let record = MaterialRecord {
        id: "receipt".into(),
        scope_id: s.project().id.clone(),
        basis: buying.rows[0].basis.clone(),
        available_quantity: 1.,
        ordered_quantity: 0.,
        received_quantity: 0.,
        source: "Shop stock checked".into(),
        recorded_revision: 0,
    };
    s.record_material(record).unwrap();
    let accepted = s.project().clone();
    assert!(s.apply(old).is_err());
    assert_eq!(s.project(), &accepted);
    let old = s.preview_project(resized(&s, 40));
    s.record_handoff().unwrap();
    assert!(s.validate_change(&old).is_err());
    let path = std::env::temp_dir().join(format!("cabinet-preview-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(s.project(), &path).unwrap();
    let old = s.preview_project(resized(&s, 40));
    let identity = s.project().id.clone();
    let revision = s.project().revision;
    s.open(&path).unwrap();
    assert_eq!(s.project().id, identity);
    assert_eq!(s.project().revision, revision);
    assert!(s.validate_change(&old).is_err());
    let other = Session::new(s.project().clone());
    assert!(
        other
            .validate_change(&s.preview_project(resized(&s, 40)))
            .is_err()
    );
    std::fs::remove_file(path).unwrap();
}
#[test]
fn no_op_and_presentation_annotation_do_not_change_prepared_geometry() {
    let mut s = session();
    let before = s.project().clone();
    let mut preview = s.preview_project(before.clone());
    preview.annotate(["A human explanation".into()]);
    assert_eq!(preview.project(), &before);
    assert!(preview.summary().last().unwrap().contains("human"));
    s.apply(preview).unwrap();
    assert_eq!(s.project(), &before);
    assert!(!s.dirty);
}
