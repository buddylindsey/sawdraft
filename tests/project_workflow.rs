use sawdraft::{
    application::{Session, fit_run, part_fingerprint},
    defaults,
    drawing::{self, View},
    measure::Length,
    model::*,
    persistence,
};
use std::path::PathBuf;

fn fixture() -> (Project, String) {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Test run", RunKind::Wall);
    let cabinet = Cabinet::preset(CabinetKind::Base, "Three drawers");
    let id = cabinet.id.clone();
    run.cabinets.push(cabinet);
    p.rooms[0].runs.push(run);
    (p, id)
}
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!("cabinet-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn exact_fraction_metric_round_trip_and_bad_inputs() {
    let value: Length = "24 1/2 in".parse().unwrap();
    assert_eq!(value, Length::inch(49, 2));
    assert_eq!("609.6 mm".parse::<Length>().unwrap(), Length::whole(24));
    assert_eq!("8 ft".parse::<Length>().unwrap(), Length::whole(96));
    let exact = Length::mm(3981, 5);
    for _ in 0..100 {
        let encoded = serde_json::to_string(&exact).unwrap();
        assert_eq!(serde_json::from_str::<Length>(&encoded).unwrap(), exact);
    }
    for bad in [
        "1/0",
        "NaN",
        "1/-2",
        "--5",
        "9999999999999999999999999 in",
        "1.1234567",
    ] {
        assert!(bad.parse::<Length>().is_err(), "{bad}");
    }
}
#[test]
fn native_schema_rejects_unknown_fields_newer_version_and_duplicate_ids() {
    let (p, _) = fixture();
    let text = serde_json::to_string(&p).unwrap();
    assert_eq!(p, persistence::parse_project(&text).unwrap());
    let mut value = serde_json::to_value(&p).unwrap();
    value["oops"] = true.into();
    assert!(
        persistence::parse_project(&value.to_string())
            .unwrap_err()
            .contains("oops")
    );
    value = serde_json::to_value(&p).unwrap();
    value["format_version"] = (p.format_version + 1).into();
    assert!(
        persistence::parse_project(&value.to_string())
            .unwrap_err()
            .contains("Unsupported")
    );
    let mut p = p;
    p.rooms[0].runs[0].cabinets[0].sections[0].fronts[1].id =
        p.rooms[0].runs[0].cabinets[0].sections[0].fronts[0]
            .id
            .clone();
    assert!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap())
            .unwrap_err()
            .contains("Duplicate")
    );
}
#[test]
fn manufactured_drawers_use_exact_2025_hardware_width() {
    let (p, id) = fixture();
    let session = Session::new(p);
    let openings: Vec<_> = session
        .design()
        .openings
        .iter()
        .filter(|o| o.cabinet_id == id && o.drawer_inside_width.is_some())
        .collect();
    assert_eq!(openings.len(), 3);
    for o in openings {
        assert_eq!(o.width, Length::whole(33));
        // Independent conversion of the manufacturer's worked 796.2 mm result.
        assert_eq!(o.drawer_inside_width, Some(Length::inch(3981, 127)));
        assert_eq!(o.drawer_outside_width, Some(Length::inch(16559, 508)));
        assert_ne!(o.drawer_inside_width, Some("31 3/8".parse().unwrap()));
        assert_ne!(o.drawer_inside_width, Some("30 1/8".parse().unwrap()));
    }
}
#[test]
fn save_backup_recovery_preserve_last_deliberate_design() {
    let (p, _) = fixture();
    let dir = temp();
    let path = dir.join("house.cabinet.json");
    let mut s = Session::new(p);
    s.save_as(&path).unwrap();
    let saved = s.project().clone();
    let mut edited = s.project().clone();
    edited.name = "Work in progress".into();
    let preview = s.preview_project(edited);
    s.apply(preview).unwrap();
    let recovery = s.save_recovery().unwrap().unwrap();
    assert!(recovery.exists());
    assert_eq!(persistence::load_project(&path).unwrap(), saved);
    assert_eq!(
        persistence::read_recovery(&path).unwrap().unwrap().name,
        "Work in progress"
    );
    s.save().unwrap();
    assert_eq!(
        persistence::load_project(&PathBuf::from(format!("{}.bak1", path.display()))).unwrap(),
        saved
    );
    let expected_project = s.project().clone();
    let expected_parts = s.design().parts.clone();
    // A second editing Session must wait until the original owner closes.
    drop(s);
    let mut reopened = Session::new(defaults::legacy_project());
    reopened.open(&path).unwrap();
    assert_eq!(*reopened.project(), expected_project);
    assert_eq!(reopened.design().parts, expected_parts);
    assert!(reopened.save_as(&dir.join("missing/failure.json")).is_err());
    assert_eq!(persistence::load_project(&path).unwrap(), expected_project);
}
#[test]
fn import_reusable_cabinet_reuses_identical_profiles_and_preserves_existing_rooms() {
    let (p, id) = fixture();
    let mut s = Session::new(p);
    let room = s.project().rooms[0].id.clone();
    let run = s.project().rooms[0].runs[0].id.clone();
    let doc = persistence::cabinet_document(s.project(), &id).unwrap();
    let preview = s
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room, &run)
        .unwrap();
    assert_eq!(s.project().rooms[0].runs[0].cabinets.len(), 1);
    assert_eq!(preview.project().rooms[0].runs[0].cabinets.len(), 2);
    assert_eq!(preview.project().profiles.len(), 1);
    s.apply(preview).unwrap();
    assert_ne!(
        s.project().rooms[0].runs[0].cabinets[0].id,
        s.project().rooms[0].runs[0].cabinets[1].id
    );
    persistence::validate_references(s.project()).unwrap();
    let mut foreign = defaults::legacy_project();
    foreign.name = "Unrelated house".into();
    assert!(
        s.preview_import(&serde_json::to_string(&foreign).unwrap(), &room, &run)
            .unwrap_err()
            .contains("different")
    );
}
#[test]
fn standalone_duplicate_definitions_are_rejected_before_reconciliation() {
    let (p, id) = fixture();
    let mut doc = persistence::cabinet_document(&p, &id).unwrap();
    let mut duplicate = doc.materials[0].clone();
    duplicate.thickness = "23/32".parse().unwrap();
    doc.materials.push(duplicate);
    assert!(
        persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap())
            .unwrap_err()
            .contains("Duplicate")
    );
}
#[test]
fn conflicting_imported_material_is_namespaced_not_overwritten() {
    let (p, id) = fixture();
    let s = Session::new(p);
    let mut doc = persistence::cabinet_document(s.project(), &id).unwrap();
    doc.materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = "23/32".parse().unwrap();
    let preview = s
        .preview_import(
            &serde_json::to_string(&doc).unwrap(),
            &s.project().rooms[0].id,
            &s.project().rooms[0].runs[0].id,
        )
        .unwrap();
    assert_eq!(
        preview.project().material("ply34").unwrap().thickness,
        "3/4".parse().unwrap()
    );
    let imported = preview.project().rooms[0].runs[0].cabinets.last().unwrap();
    assert_ne!(imported.profile_id, "house-face-frame-v1");
    assert_eq!(
        preview
            .project()
            .material(&preview.project().profile(imported).unwrap().case_material)
            .unwrap()
            .thickness,
        "23/32".parse().unwrap()
    );
}
#[test]
fn changes_to_cut_parts_show_physical_dimensions_and_survive_undo() {
    let (p, id) = fixture();
    let mut s = Session::new(p);
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| {
            p.cabinet_id == id && p.role.contains("bottom") && !p.role.contains("drawer") && p.ready
        })
        .expect("ready cabinet bottom")
        .clone();
    s.mark_progress(&part.id, BuildState::Cut).unwrap();
    let original = s.project().progress[&part.id].clone();
    let mut changed = s.project().clone();
    changed.cabinet_mut(&id).unwrap().width = Length::whole(40);
    let preview = s.preview_project(changed);
    assert!(preview.impacts().iter().any(|i| i.part_id == part.id));
    let impact = preview
        .impacts()
        .iter()
        .find(|i| i.part_id == part.id)
        .unwrap();
    assert_eq!(impact.before, part);
    assert_ne!(
        part_fingerprint(&impact.before),
        part_fingerprint(impact.after.as_ref().unwrap())
    );
    s.apply(preview).unwrap();
    assert_eq!(s.project().progress[&part.id], original);
    assert!(!s.project().build_history.is_empty());
    assert!(s.undo());
    assert_eq!(s.project().progress[&part.id].state, BuildState::Cut);
    assert_eq!(
        s.project().progress[&part.id].original.as_ref().unwrap(),
        &part
    );
    assert!(s.redo());
    assert_eq!(s.project().progress[&part.id], original);
}
#[test]
fn fitting_preserves_locked_widths_and_accounts_for_allowance() {
    let (mut p, _) = fixture();
    let run = &mut p.rooms[0].runs[0];
    run.length = Length::whole(72);
    run.cabinets[0].width = Length::whole(30);
    let mut c = Cabinet::preset(CabinetKind::Base, "Adjustable");
    c.width = Length::whole(30);
    c.width_locked = false;
    run.cabinets.push(c);
    let id = run.id.clone();
    let next = fit_run(&p, &id).unwrap();
    let result = &next.rooms[0].runs[0];
    assert_eq!(result.cabinets[0].width, Length::whole(30));
    assert_eq!(result.cabinets[1].width, "41 1/2".parse().unwrap());
    assert_eq!(p.rooms[0].runs[0].cabinets[1].width, Length::whole(30));
    p.rooms[0].runs[0].length = Length::whole(20);
    assert!(fit_run(&p, &id).is_err());
}
#[test]
fn all_sides_and_part_drawings_are_derived_and_labeled() {
    let (mut p, id) = fixture();
    p.cabinet_mut(&id).unwrap().name = "<Kitchen & drawers>".into();
    let s = Session::new(p);
    for view in View::ALL {
        let scene = drawing::cabinet_scene(s.project(), s.design(), &id, view, None, true);
        assert!(scene.shapes.len() > 4);
        assert!(scene.width > 0. && scene.height > 0.);
        let svg = drawing::scene_svg(&scene);
        assert!(svg.contains("&lt;Kitchen &amp; drawers&gt;"));
        assert!(!svg.contains("<Kitchen & drawers>"));
    }
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == id)
        .unwrap();
    let svg = drawing::scene_svg(&drawing::part_scene(
        s.project(),
        s.design(),
        &part.id,
        true,
    ));
    assert!(svg.contains(&part.id));
    assert!(svg.contains("RAW"));
    assert!(svg.contains("FINISHED"));
}
#[test]
fn one_invalid_cabinet_does_not_hide_unaffected_valid_parts() {
    let (mut p, id) = fixture();
    let mut invalid = Cabinet::preset(CabinetKind::Base, "Invalid width");
    invalid.width = Length::ZERO;
    invalid.offset = Length::whole(48);
    p.rooms[0].runs[0].cabinets.push(invalid);
    let session = Session::new(p);
    assert!(
        session
            .design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error)
    );
    assert!(
        session
            .design()
            .parts
            .iter()
            .any(|part| part.cabinet_id == id && part.ready)
    );
}
#[test]
fn hardware_accessory_references_are_validated_and_cycles_rejected() {
    let (mut p, _) = fixture();
    p.hardware
        .iter_mut()
        .find(|h| h.id == "pull")
        .unwrap()
        .accessories
        .push(AccessoryRequirement {
            hardware_id: "pull".into(),
            quantity: 1,
        });
    assert!(
        persistence::parse_project(&serde_json::to_string(&p).unwrap())
            .unwrap_err()
            .contains("Cyclic")
    );
}
#[test]
fn upper_height_uses_reference_measurements_only() {
    let mut run = Run::new("Uppers", RunKind::Wall);
    assert_eq!(run.upper_height(Length::whole(108)), Length::whole(54));
    run.ceiling_allowance = Length::whole(3);
    assert_eq!(run.upper_height(Length::whole(108)), Length::whole(51));
}

#[test]
fn recovery_detection_compares_content_even_at_equal_or_lower_revisions() {
    let dir = temp();
    let path = dir.join("house.cabinet.json");
    let (mut p, _) = fixture();
    p.revision = 10;
    persistence::save_project(&p, &path).unwrap();
    for revision in [10, 9] {
        let mut changed = p.clone();
        changed.revision = revision;
        changed.name = "Unsaved changes".into();
        persistence::save_recovery(&changed, &path).unwrap();
        assert_eq!(persistence::read_recovery(&path).unwrap(), Some(changed));
    }
    persistence::save_recovery(&p, &path).unwrap();
    assert!(persistence::read_recovery(&path).unwrap().is_none());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn save_as_preserves_legacy_checkpoint_and_changes_current_file_without_rewriting_original() {
    let dir = temp();
    let old = dir.join("original.cabinet.json");
    let next = dir.join("alternative.cabinet.json");
    let (p, _) = fixture();
    let mut s = Session::new(p);
    s.save_as(&old).unwrap();
    let original = persistence::load_project(&old).unwrap();
    let mut draft = s.project().clone();
    draft.name = "Alternative".into();
    s.apply(s.preview_project(draft)).unwrap();
    let checkpoint = s.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    s.save_as(&next).unwrap();
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
    assert_eq!(s.path.as_ref(), Some(&next));
    assert!(!s.dirty);
    assert_eq!(persistence::load_project(&next).unwrap(), *s.project());
    assert_eq!(persistence::load_project(&old).unwrap(), original);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn failed_save_as_preserves_current_file_dirty_design_and_checkpoint() {
    let dir = temp();
    let path = dir.join("house.json");
    let (p, _) = fixture();
    let mut s = Session::new(p);
    s.save_as(&path).unwrap();
    let saved = persistence::load_project(&path).unwrap();
    let mut draft = s.project().clone();
    draft.name = "Unsaved".into();
    s.apply(s.preview_project(draft)).unwrap();
    let checkpoint = s.save_recovery().unwrap().unwrap();
    let before = s.project().clone();
    assert!(s.save_as(&dir.join("missing/file.json")).is_err());
    assert!(s.dirty && checkpoint.exists());
    assert_eq!(s.path.as_ref(), Some(&path));
    assert_eq!(s.project(), &before);
    assert_eq!(persistence::load_project(&path).unwrap(), saved);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn changed_checkpoint_is_preserved_during_autosave_and_successful_save_cleanup() {
    let dir = temp();
    let path = dir.join("house.json");
    let (p, _) = fixture();
    let mut s = Session::new(p);
    s.save_as(&path).unwrap();
    let mut next = s.project().clone();
    next.name = "Current changes".into();
    s.apply(s.preview_project(next)).unwrap();
    s.save_recovery().unwrap();
    let mut other = s.project().clone();
    other.name = "Another writer".into();
    persistence::save_recovery(&other, &path).unwrap();
    assert!(s.save_recovery().is_err());
    s.save().unwrap();
    assert!(!s.dirty); // #30: routine saving no longer attempts checkpoint cleanup.
    assert_eq!(
        persistence::load_project(&persistence::recovery_path(&path)).unwrap(),
        other
    );
    assert_eq!(persistence::load_project(&path).unwrap(), *s.project());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn exact_recovery_restore_and_dismissal_do_not_prepare_or_overwrite_the_saved_design() {
    let dir = temp();
    let path = dir.join("house.json");
    let (saved, id) = fixture();
    persistence::save_project(&saved, &path).unwrap();
    let mut checkpoint = saved.clone();
    checkpoint.revision = 0;
    checkpoint.cabinet_mut(&id).unwrap().width = Length::whole(1); // structurally valid JSON, invalid design still recoverable
    persistence::save_recovery(&checkpoint, &path).unwrap();
    let mut s = Session::new(saved.clone());
    s.path = Some(path.clone());
    s.discover_recovery().unwrap();
    s.restore_recovery().unwrap();
    assert_eq!(s.project(), &checkpoint);
    assert!(s.dirty);
    assert_eq!(persistence::load_project(&path).unwrap(), saved);
    s.discard_recovery().unwrap();
    assert!(!persistence::recovery_path(&path).exists());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn autosave_does_not_overwrite_an_unrelated_checkpoint() {
    let dir = temp();
    let path = dir.join("unsaved.json");
    let (p, _) = fixture();
    let other = defaults::legacy_project();
    persistence::save_recovery(&other, &path).unwrap();
    let mut s = Session::new(p);
    s.path = Some(path.clone());
    s.dirty = true;
    assert!(s.save_recovery().unwrap_err().contains("Save As"));
    assert_eq!(
        persistence::load_project(&persistence::recovery_path(&path)).unwrap(),
        other
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_identical_legacy_checkpoint_is_observed_without_prompt_and_can_autosave_new_edits() {
    let dir = temp();
    let path = dir.join("house.json");
    let (p, _) = fixture();
    persistence::save_project(&p, &path).unwrap();
    persistence::save_recovery(&p, &path).unwrap();
    let mut s = Session::new(p);
    s.path = Some(path.clone());
    assert!(s.discover_recovery().unwrap().is_none());
    let mut next = s.project().clone();
    next.name = "New edits".into();
    s.apply(s.preview_project(next)).unwrap();
    s.save_recovery().unwrap();
    assert_eq!(
        persistence::read_recovery(&path).unwrap(),
        Some(s.project().clone())
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn revision_only_recovery_does_not_prompt_but_keeps_exact_checkpoint_ownership() {
    let dir = temp();
    let path = dir.join("house.json");
    let (mut saved, _) = fixture();
    saved.revision = 10;
    persistence::save_project(&saved, &path).unwrap();
    for revision in [9, 11] {
        let mut checkpoint = saved.clone();
        checkpoint.revision = revision;
        persistence::save_recovery(&checkpoint, &path).unwrap();
        let mut s = Session::new(saved.clone());
        s.path = Some(path.clone());
        assert!(s.discover_recovery().unwrap().is_none());
        let mut next = s.project().clone();
        next.name = "Real edits".into();
        s.apply(s.preview_project(next)).unwrap();
        s.save_recovery().unwrap();
        let expected = s.project().clone();
        assert_eq!(
            persistence::read_recovery(&path).unwrap(),
            Some(expected.clone())
        );
        s.discover_recovery().unwrap();
        s.restore_recovery().unwrap();
        assert_eq!(s.project(), &expected);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
