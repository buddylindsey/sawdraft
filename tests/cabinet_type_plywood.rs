//! Issue #52 acceptance via the same prepared Session candidates used by the GUI.
#[path = "support/type_plywood.rs"]
mod support;
use sawdraft::{
    application::Session, bookcase, construction::MaterialRole, full_height, model::*, persistence,
};
use serde_json::json;
use support::*;

#[test]
fn independent_types_resolve_bookcase_ownership_before_module_kind() {
    let f = fixture();
    let mut s = Session::new(f.project);
    let before = s.project().clone();
    apply(&mut s, all_choices());
    for id in ["support", "drawers", "doors"] {
        assert_role(&s, id, MaterialRole::Case, "maple-34");
        assert_role(&s, id, MaterialRole::Back, "maple-14");
    }
    assert_role(&s, "drawers", MaterialRole::Drawer, "maple-58");
    assert_role(&s, "drawers", MaterialRole::DrawerBottom, "maple-14");
    assert_role(&s, "upper", MaterialRole::Case, "oak-34");
    assert_role(&s, "tall", MaterialRole::Case, "birch-34");
    for id in &full_height::group(s.project(), &f.stack).unwrap().2.columns[0].modules {
        assert_role(&s, id, MaterialRole::Case, "birch-34");
    }
    for root in [&f.floor, &f.supported] {
        let ids = modules(s.project(), root);
        for id in &ids {
            assert_role(&s, id, MaterialRole::Case, "walnut-34");
            assert_role(&s, id, MaterialRole::Back, "walnut-14");
        }
        let shelves: Vec<_> = s
            .design()
            .parts
            .iter()
            .filter(|p| ids.contains(&p.cabinet_id) && p.role == "shelf")
            .collect();
        assert_eq!(shelves.len(), 4);
        assert!(shelves.iter().all(|p| p.material_id == "walnut-34"));
    }
    assert_eq!(
        s.project().rooms,
        before.rooms,
        "type selection must not pin cabinets or alter layout"
    );
    assert_eq!(s.project().profiles, before.profiles);
    // The full-height choice must be live, not merely its initial project fallback.
    apply(
        &mut s,
        json!({"full_height":{"general":"oak"},"bookcase":{"general":"walnut"}}),
    );
    assert_role(&s, "drawers", MaterialRole::Case, "birch-34");
    assert_role(&s, "tall", MaterialRole::Case, "oak-34");
    for id in &full_height::group(s.project(), &f.stack).unwrap().2.columns[0].modules {
        assert_role(&s, id, MaterialRole::Case, "oak-34");
    }
}

#[test]
fn repeated_changes_keep_role_exceptions_and_reset_restores_live_inheritance() {
    let f = fixture();
    let mut p = f.project;
    // Existing portable explicit choices are also exceptions to type defaults.
    p.cabinet_mut("doors")
        .unwrap()
        .plywood_context
        .insert(MaterialRole::Case, PlywoodChoice::FamilyId("birch".into()));
    p.plywood_defaults
        .as_mut()
        .unwrap()
        .roles
        .insert(MaterialRole::Back, "oak".into());
    let mut s = Session::new(p);
    for family in ["walnut", "maple"] {
        apply(
            &mut s,
            json!({"base":{"general":family,"roles":{"back":"walnut"}},"bookcase":{"roles":{"back":"walnut"}}}),
        );
        assert_role(&s, "drawers", MaterialRole::Case, &format!("{family}-34"));
        assert_role(&s, "doors", MaterialRole::Case, "birch-34");
        assert_role(&s, "drawers", MaterialRole::Back, "walnut-14");
        assert_role(&s, "upper", MaterialRole::Back, "oak-14");
        for id in modules(s.project(), &f.floor) {
            assert_role(&s, &id, MaterialRole::Case, "birch-34");
            assert_role(&s, &id, MaterialRole::Back, "walnut-14");
        }
    }
    // Removing a role inherits the same level's general before project roles.
    apply(&mut s, json!({"base":{"general":"maple"}}));
    assert_role(&s, "drawers", MaterialRole::Back, "maple-14");
    apply(&mut s, serde_json::Value::Null);
    assert_role(&s, "drawers", MaterialRole::Case, "birch-34");
    assert_role(&s, "drawers", MaterialRole::Back, "oak-14");
    let mut next = s.project().clone();
    next.plywood_defaults.as_mut().unwrap().general = Some("maple".into());
    s.apply(s.preview_project(next)).unwrap();
    assert_role(&s, "drawers", MaterialRole::Case, "maple-34");
    assert_role(&s, "doors", MaterialRole::Case, "birch-34");
    // Reset the existing explicit role; subsequent type changes must reach it.
    let mut next = s.project().clone();
    next.cabinet_mut("doors").unwrap().plywood_context.clear();
    s.apply(s.preview_project(next)).unwrap();
    apply(&mut s, json!({"base":{"general":"walnut"}}));
    assert_role(&s, "doors", MaterialRole::Case, "walnut-34");
    assert_role(&s, "drawers", MaterialRole::Case, "walnut-34");
}

#[test]
fn preview_noop_undo_and_reopen_preserve_sparse_choices_and_physical_facts() {
    let f = fixture();
    let p = bookcase::set_shelf_kind(&f.project, &f.floor, ShelfKind::Fixed).unwrap();
    let p = bookcase::set_verification(&p, &f.floor, "Test fixture only".into(), true).unwrap();
    let mut s = Session::new(p);
    let started = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == f.floor && p.role == "case-side")
        .unwrap()
        .clone();
    s.record_part_quantities(&started.id, 1, 1).unwrap();
    s.record_handoff().unwrap();
    let before = s.project().clone();
    let choice = json!({"bookcase":{"general":"walnut","roles":{"back":"walnut"}}});
    let cancelled = s.preview_project(selected(&before, choice.clone()));
    assert!(cancelled.blocking_errors().is_empty());
    assert!(cancelled.impacts().iter().any(|i| i.part_id == started.id));
    drop(cancelled);
    assert_eq!(s.project(), &before);
    apply(&mut s, choice.clone());
    let accepted = s.project().clone();
    s.apply(s.preview_project(accepted.clone())).unwrap();
    assert_eq!(
        s.project(),
        &accepted,
        "no-op must not create pins or revisions"
    );
    assert_eq!(accepted.rooms, before.rooms);
    assert_eq!(accepted.progress, before.progress);
    assert_eq!(accepted.workshop_handoff, before.workshop_handoff);
    assert_eq!(accepted.material_records, before.material_records);
    let path = std::env::temp_dir().join(format!("type-defaults-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(s.project(), &path).unwrap();
    let loaded = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded, accepted);
    assert_eq!(choices(&loaded), choice);
    assert!(
        loaded.format_version > 20,
        "type defaults require a new version; v20 is frozen"
    );
    let mut frozen = serde_json::to_value(&loaded).unwrap();
    frozen["format_version"] = json!(20);
    assert!(persistence::parse_project(&serde_json::to_string(&frozen).unwrap()).is_err());
    assert!(s.undo());
    assert_eq!(
        choices(s.project()),
        choices(&before),
        "no-op must not consume an undo step"
    );
    assert_role(&s, &f.floor, MaterialRole::Case, "birch-34");
    assert!(s.redo());
    assert_eq!(choices(s.project()), choice);
    assert_eq!(s.project().progress, before.progress);
    assert_eq!(s.project().workshop_handoff, before.workshop_handoff);
    assert!(s.design().parts.iter().any(|p| p.id == started.id));
    // Reopened sparse choices stay live, including explicit matching-general back.
    let mut reopened = Session::new(loaded);
    apply(
        &mut reopened,
        json!({"bookcase":{"general":"oak","roles":{"back":"walnut"}}}),
    );
    for id in modules(reopened.project(), &f.floor) {
        assert_role(&reopened, &id, MaterialRole::Case, "oak-34");
        assert_role(&reopened, &id, MaterialRole::Back, "walnut-14");
    }
    // Existing linked modules and newly generated modules share the type default.
    let mut next = reopened.project().clone();
    next.rooms[0].ceiling = l("210");
    let next = bookcase::configure(
        &next,
        &f.floor,
        l("30"),
        l("12"),
        Some(l("200")),
        None,
        false,
    )
    .unwrap();
    let next = bookcase::split(&next, &f.floor).unwrap();
    reopened.apply(reopened.preview_project(next)).unwrap();
    assert!(modules(reopened.project(), &f.floor).len() > 2);
    for id in modules(reopened.project(), &f.floor) {
        assert_role(&reopened, &id, MaterialRole::Case, "oak-34");
        assert_role(&reopened, &id, MaterialRole::Back, "walnut-14");
        assert!(
            reopened
                .project()
                .cabinet(&id)
                .unwrap()
                .2
                .plywood_context
                .is_empty()
        );
    }
}
