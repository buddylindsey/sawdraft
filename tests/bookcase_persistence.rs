use sawdraft::{
    bookcase, defaults,
    measure::Length,
    model::{Cabinet, CabinetKind, Run, RunKind},
    persistence,
};

fn project_with_cabinet() -> (sawdraft::model::Project, String) {
    let mut project = defaults::legacy_project();
    let mut run = Run::new("Test run", RunKind::Wall);
    let cabinet = Cabinet::preset(CabinetKind::Base, "Base");
    let id = cabinet.id.clone();
    run.cabinets.push(cabinet);
    project.rooms[0].runs.push(run);
    (project, id)
}

fn linked_bookcase() -> (sawdraft::model::Project, String) {
    let (mut project, base_id) = project_with_cabinet();
    {
        let base = project.cabinet_mut(&base_id).unwrap();
        base.width = Length::whole(36);
        base.height = Length::whole(35);
        base.depth = Length::whole(24);
    }
    let (project, root_id) = bookcase::add(
        &project,
        &project.rooms[0].runs[0].id,
        0,
        Length::ZERO,
        Length::whole(36),
        Some(&base_id),
    )
    .unwrap();
    (project, root_id)
}

#[test]
fn project_v7_migrates_to_v8_without_changing_geometry() {
    let (mut project, id) = project_with_cabinet();
    project.profiles[0].drawer_rail_default = sawdraft::model::DrawerRailDefault::FullWidth;
    let mut old = serde_json::to_value(&project).unwrap();
    old["format_version"] = 7.into();
    let loaded = persistence::parse_project(&old.to_string()).unwrap();
    assert_eq!(loaded.format_version, 24);
    assert_eq!(
        loaded.cabinet(&id).unwrap().2,
        project.cabinet(&id).unwrap().2
    );
    assert_eq!(
        loaded.rooms[0].runs[0].built_ins,
        project.rooms[0].runs[0].built_ins
    );
}

#[test]
fn cabinet_v4_migrates_to_v5_without_changing_geometry() {
    let (mut project, id) = project_with_cabinet();
    project.profiles[0].drawer_rail_default = sawdraft::model::DrawerRailDefault::FullWidth;
    let mut old =
        serde_json::to_value(persistence::cabinet_document(&project, &id).unwrap()).unwrap();
    old["format_version"] = 4.into();
    // The frozen template predates portable finish context.
    old["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    let loaded = persistence::parse_cabinet(&old.to_string()).unwrap();
    assert_eq!(loaded.format_version, 14);
    assert_eq!(loaded.cabinet.width, project.cabinet(&id).unwrap().2.width);
    assert_eq!(
        loaded.cabinet.height,
        project.cabinet(&id).unwrap().2.height
    );
}

#[test]
fn linked_bookcase_metadata_round_trips_with_modules_and_shelves() {
    let (project, root_id) = linked_bookcase();
    let original = bookcase::group(&project, &root_id).unwrap().2.columns[0]
        .modules
        .clone();
    let saved = serde_json::to_string(&project).unwrap();
    let loaded = persistence::parse_project(&saved).unwrap();
    let root = loaded.cabinet(&root_id).unwrap().2;
    assert!(root.bookcase.as_ref().unwrap().match_base_width);
    assert!(root.bookcase.as_ref().unwrap().base_cabinet_id.is_some());
    let reopened = bookcase::group(&loaded, &root_id).unwrap().2;
    assert_eq!(reopened.columns[0].modules, original);
    assert_eq!(
        bookcase::shelves(&project, &root_id),
        bookcase::shelves(&loaded, &root_id)
    );
}

#[test]
fn cross_run_bookcase_support_is_rejected() {
    let (mut project, root_id) = linked_bookcase();
    let mut other_run = Run::new("Other run", RunKind::Wall);
    let mut other_base = Cabinet::preset(CabinetKind::Base, "Other base");
    other_base.id = "other-base".into();
    other_run.cabinets.push(other_base);
    project.rooms[0].runs.push(other_run);
    project
        .cabinet_mut(&root_id)
        .unwrap()
        .bookcase
        .as_mut()
        .unwrap()
        .base_cabinet_id = Some("other-base".into());
    let error = persistence::parse_project(&serde_json::to_string(&project).unwrap()).unwrap_err();
    assert!(error.contains("same run") || error.contains("support"));
}

#[test]
fn standalone_export_detaches_bookcase_intent() {
    let (project, root_id) = linked_bookcase();
    let doc = persistence::cabinet_document(&project, &root_id).unwrap();
    assert_eq!(doc.format_version, 14);
    assert_eq!(doc.cabinet.bookcase, None);
    assert_eq!(doc.cabinet.stack_group, None);
}

#[test]
fn malformed_bookcase_metadata_is_rejected_by_schema() {
    let (project, _) = project_with_cabinet();
    let mut value = serde_json::to_value(project).unwrap();
    value["rooms"][0]["runs"][0]["cabinets"][0]["bookcase"] = serde_json::json!({
        "base_cabinet_id": null,
        "match_base_width": true,
        "unexpected": false
    });
    let error = persistence::parse_project(&value.to_string()).unwrap_err();
    assert!(error.contains("unexpected") || error.contains("additional properties"));
}

#[test]
fn detached_floor_module_import_preserves_parts_without_inventing_a_structural_shelf() {
    use sawdraft::{application::Session, engine, model::*};
    let (mut original, _) = project_with_cabinet();
    original.rooms[0].runs[0].length = Length::whole(180);
    original.rooms[0].width = Length::whole(240);
    let run = original.rooms[0].runs[0].id.clone();
    let (original, id) = bookcase::add(
        &original,
        &run,
        0,
        Length::whole(60),
        Length::whole(36),
        None,
    )
    .unwrap();
    let doc = persistence::cabinet_document(&original, &id).unwrap();
    assert!(doc.cabinet.omit_tall_middle_shelf);
    assert!(doc.cabinet.bookcase.is_none());
    let parsed = persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap();
    assert!(parsed.cabinet.omit_tall_middle_shelf);
    let (target, _) = project_with_cabinet();
    let room = target.rooms[0].id.clone();
    let run = target.rooms[0].runs[0].id.clone();
    let session = Session::new(target);
    let preview = session
        .preview_import(&serde_json::to_string(&parsed).unwrap(), &room, &run)
        .unwrap();
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    let imported = preview.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.omit_tall_middle_shelf)
        .unwrap();
    assert_ne!(imported.id, id);
    fn physical_parts(p: &Project, id: &str) -> Vec<Part> {
        let mut parts: Vec<_> = engine::calculate(p)
            .parts
            .into_iter()
            .filter(|part| part.cabinet_id == id && part.role != "platform")
            .map(|mut part| {
                part.id.clear();
                part.cabinet_id.clear();
                part.run_id.clear();
                part.room_id.clear();
                part.ready = false;
                part.notes.clear();
                part.shared_with.clear();
                part
            })
            .collect();
        parts.sort_by(|a, b| a.name.cmp(&b.name));
        parts
    }
    let before = physical_parts(&original, &id);
    let after = physical_parts(preview.project(), &imported.id);
    assert_eq!(before, after);
    assert!(!after.iter().any(|part| part.role == "fixed-shelf"));
    assert!(
        preview
            .design()
            .issues
            .iter()
            .any(|i| i.entity_id == imported.id
                && i.field == "tall_middle"
                && i.severity == Severity::Provisional)
    );
    let mut old_tall = Cabinet::preset(CabinetKind::Tall, "Pantry");
    old_tall.id = "legacy-tall".into();
    let mut old = session.project().clone();
    old_tall.offset = Length::whole(60);
    old.rooms[0].runs[0].cabinets.push(old_tall);
    assert!(
        engine::calculate(&old)
            .parts
            .iter()
            .any(|part| part.cabinet_id == "legacy-tall" && part.role == "fixed-shelf")
    );
}

#[test]
fn canonical_bookcase_repeated_disk_open_save_preserves_whole_project_and_parts() {
    use sawdraft::{application::Session, engine};
    let (project, _) = linked_bookcase();
    let expected_parts = engine::calculate(&project).parts;
    let dir = std::env::temp_dir().join(format!("bookcase-roundtrip-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("bookcase.cabinet.json");
    persistence::save_project(&project, &path).unwrap();
    for _ in 0..5 {
        let mut session = Session::new(defaults::empty_project());
        session.open(&path).unwrap();
        assert_eq!(session.project(), &project);
        assert_eq!(session.design().parts, expected_parts);
        assert!(!session.dirty);
        session.save().unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}

// Characterization of a known alpha blocker, not an endorsement of silent repair.
// Keep the original input outside Session::new: that constructor also normalizes.
#[test]
fn noncanonical_linked_bookcase_load_currently_changes_saved_geometry() {
    let (mut project, root_id) = linked_bookcase();
    project.cabinet_mut(&root_id).unwrap().width = Length::whole(30);
    let dir = std::env::temp_dir().join(format!("bookcase-noncanonical-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("noncanonical.cabinet.json");
    persistence::save_project(&project, &path).unwrap();
    let saved_bytes = std::fs::read(&path).unwrap();
    let written: sawdraft::model::Project = serde_json::from_slice(&saved_bytes).unwrap();
    assert_eq!(
        written, project,
        "Save currently accepts this inconsistent geometry"
    );
    let loaded = persistence::load_project(&path).unwrap();
    assert_eq!(
        project.cabinet(&root_id).unwrap().2.width,
        Length::whole(30)
    );
    assert_eq!(loaded.cabinet(&root_id).unwrap().2.width, Length::whole(36));
    assert_ne!(
        sawdraft::engine::calculate(&project).parts,
        sawdraft::engine::calculate(&loaded).parts
    );
    let session = sawdraft::application::Session::new(loaded);
    assert!(
        !session.dirty,
        "Current behavior does not expose the geometry repair as an edit"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        saved_bytes,
        "Loading alone must not write the file"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
