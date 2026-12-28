#[path = "support/type_plywood.rs"]
mod support;

use sawdraft::{
    application::Session,
    construction::{EffectiveConstruction, MaterialRole, PlywoodSource},
    persistence,
};
use support::*;

#[test]
fn invalid_individual_selections_leave_session_unchanged() {
    let f = fixture();
    let s = Session::new(f.project);
    let before = s.project().clone();
    assert!(s.preview_replace_cabinet_plywood("missing", None).is_err());
    assert!(
        s.preview_replace_cabinet_plywood("doors", Some("missing"))
            .is_err()
    );
    assert!(
        s.preview_cabinet_plywood_role("doors", MaterialRole::Frame, None)
            .is_err()
    );
    assert!(
        s.preview_cabinet_plywood_role("doors", MaterialRole::Back, Some("missing"))
            .is_err()
    );
    let mut invalid = serde_json::to_value(s.project()).unwrap();
    invalid["rooms"][0]["runs"][0]["cabinets"][0]["plywood_general_id"] = "missing".into();
    assert!(persistence::parse_project(&invalid.to_string()).is_err());
    assert_eq!(s.project(), &before);
}

#[test]
fn owner_only_general_exports_member_choices_and_remaps_conflicting_families() {
    let f = fixture();
    let mut p = f.project.clone();
    p.plywood_defaults = None;
    let mut s = Session::new(p);
    s.apply(
        s.preview_replace_cabinet_plywood(&f.floor, Some("walnut"))
            .unwrap(),
    )
    .unwrap();
    let member = modules(s.project(), &f.floor)
        .into_iter()
        .find(|id| id != &f.floor)
        .unwrap();
    let doc = persistence::cabinet_document(s.project(), &member).unwrap();
    assert_eq!(
        doc.cabinet.plywood_context.len(),
        EffectiveConstruction::PLYWOOD_ROLES.len()
    );
    let encoded = serde_json::to_string(&doc).unwrap();
    persistence::parse_cabinet(&encoded).unwrap();
    let mut target = f.project;
    target
        .plywood_families
        .iter_mut()
        .find(|f| f.id == "walnut")
        .unwrap()
        .name = "Conflicting destination catalog".into();
    let room = target.rooms[0].id.clone();
    let mut run = sawdraft::model::Run::new("Imports", sawdraft::model::RunKind::Wall);
    run.length = sawdraft::model::l("100");
    let run_id = run.id.clone();
    target.rooms[0].runs = vec![run];
    let mut destination = Session::new(target);
    destination
        .apply(
            destination
                .preview_import(&encoded, &room, &run_id)
                .unwrap(),
        )
        .unwrap();
    let imported = &destination.project().rooms[0].runs[0].cabinets[0];
    let view = destination.project().construction(imported).unwrap();
    for role in EffectiveConstruction::PLYWOOD_ROLES {
        assert_eq!(view.material_source(role), PlywoodSource::Cabinet);
        assert_ne!(view.family_id(role), Some("walnut"));
        assert_eq!(
            view.material_id(role),
            s.project()
                .construction(s.project().cabinet(&member).unwrap().2)
                .unwrap()
                .material_id(role)
        );
    }
}

#[test]
fn frozen_versions_reject_general_choices_and_migrate_absence_sparsely() {
    let f = fixture();
    let mut p = f.project;
    p.plywood_defaults = None;
    let mut project = serde_json::to_value(&p).unwrap();
    project["format_version"] = 21.into();
    let migrated = persistence::parse_project(&project.to_string()).unwrap();
    assert_eq!(migrated.format_version, 24);
    for c in migrated
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
    {
        assert!(c.plywood_general_id.is_none());
        assert!(c.plywood_context.is_empty());
        assert!(
            serde_json::to_value(c)
                .unwrap()
                .get("plywood_general_id")
                .is_none()
        );
    }
    project["rooms"][0]["runs"][0]["cabinets"][0]["plywood_general_id"] = "walnut".into();
    assert!(
        persistence::parse_project(&project.to_string())
            .unwrap_err()
            .contains("plywood_general_id")
    );
    project["format_version"] = 22.into();
    persistence::parse_project(&project.to_string()).unwrap();

    let doc = persistence::cabinet_document(&p, "doors").unwrap();
    assert_eq!(doc.format_version, 14);
    let mut cabinet = serde_json::to_value(doc).unwrap();
    cabinet["format_version"] = 11.into();
    cabinet["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    let migrated = persistence::parse_cabinet(&cabinet.to_string()).unwrap();
    assert_eq!(migrated.format_version, 14);
    assert!(migrated.cabinet.plywood_general_id.is_none());
    assert!(migrated.cabinet.plywood_context.is_empty());
    assert!(
        serde_json::to_value(&migrated).unwrap()["cabinet"]
            .get("plywood_general_id")
            .is_none()
    );
    cabinet["cabinet"]["plywood_general_id"] = "walnut".into();
    assert!(
        persistence::parse_cabinet(&cabinet.to_string())
            .unwrap_err()
            .contains("plywood_general_id")
    );
    cabinet["format_version"] = 12.into();
    persistence::parse_cabinet(&cabinet.to_string()).unwrap();
}

#[test]
fn general_choices_are_rejected_on_non_root_construction_members() {
    let f = fixture();
    // Both grouped construction kinds use the same ownership invariant.
    for root in [&f.floor, &f.stack] {
        let member = f
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .find(|c| {
                c.id != *root && f.project.construction(c).unwrap().owner().root().id == *root
            })
            .unwrap()
            .id
            .clone();
        let mut p = f.project.clone();
        p.cabinet_mut(&member).unwrap().plywood_general_id = Some("walnut".into());
        let error = persistence::validate_references(&p).unwrap_err();
        assert!(
            error.contains("general plywood selection must be stored on the construction root")
        );
        assert!(
            persistence::parse_project(&serde_json::to_string(&p).unwrap())
                .unwrap_err()
                .contains("construction root")
        );
    }
}

#[test]
fn role_reset_preserves_unrelated_member_context_and_root_general_through_normalization() {
    use sawdraft::{bookcase, model::PlywoodChoice};
    let f = fixture();
    let member = modules(&f.project, &f.floor)
        .into_iter()
        .find(|id| id != &f.floor)
        .unwrap();
    let mut p = f.project;
    p.cabinet_mut(&f.floor).unwrap().plywood_general_id = Some("walnut".into());
    let c = p.cabinet_mut(&member).unwrap();
    c.plywood_context
        .insert(MaterialRole::Back, PlywoodChoice::FamilyId("oak".into()));
    c.plywood_context
        .insert(MaterialRole::Case, PlywoodChoice::FamilyId("maple".into()));
    persistence::validate_references(&p).unwrap();
    bookcase::normalize(&mut p, None).unwrap();
    let mut session = Session::new(p);
    session
        .apply(
            session
                .preview_cabinet_plywood_role(&member, MaterialRole::Back, None)
                .unwrap(),
        )
        .unwrap();
    let p = session.project();
    let c = p.cabinet(&member).unwrap().2;
    assert!(c.plywood_general_id.is_none());
    assert!(!c.plywood_context.contains_key(&MaterialRole::Back));
    assert_eq!(
        c.plywood_context.get(&MaterialRole::Case),
        Some(&PlywoodChoice::FamilyId("maple".into()))
    );
    assert_eq!(
        p.cabinet(&f.floor).unwrap().2.plywood_general_id.as_deref(),
        Some("walnut")
    );
    assert_eq!(
        p.construction(c).unwrap().family_id(MaterialRole::Back),
        Some("walnut")
    );
    let reopened = persistence::parse_project(&serde_json::to_string(p).unwrap()).unwrap();
    assert_eq!(
        reopened.cabinet(&member).unwrap().2.plywood_context,
        c.plywood_context
    );
    assert!(
        reopened
            .cabinet(&member)
            .unwrap()
            .2
            .plywood_general_id
            .is_none()
    );
    for id in [&f.floor, &member] {
        let doc = persistence::cabinet_document(p, id).unwrap();
        let encoded = serde_json::to_string(&doc).unwrap();
        let doc = persistence::parse_cabinet(&encoded).unwrap();
        assert!(doc.cabinet.bookcase.is_none());
        let mut destination = p.clone();
        let mut run = sawdraft::model::Run::new("Import", sawdraft::model::RunKind::Wall);
        run.length = sawdraft::model::l("100");
        let run_id = run.id.clone();
        destination.rooms[0].runs.push(run);
        let mut target = Session::new(destination);
        target
            .apply(
                target
                    .preview_import(&encoded, &p.rooms[0].id, &run_id)
                    .unwrap(),
            )
            .unwrap();
        persistence::validate_references(target.project()).unwrap();
        for c in target
            .project()
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
        {
            if c.plywood_general_id.is_some() {
                assert_eq!(
                    target.project().construction(c).unwrap().owner().root().id,
                    c.id
                );
            }
        }
    }
}
