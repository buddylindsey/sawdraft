use sawdraft::{application::Session, defaults, layout, measure::Length, model::*, persistence};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(width: &str) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = l("240");
    let mut r = Run::new("Wall", RunKind::Wall);
    r.id = "wall".into();
    r.x = Length::ZERO;
    r.length = l(width);
    r.fitting_allowance = Length::ZERO;
    for (id, x) in [("a", "0"), ("b", "30")] {
        let mut c = Cabinet::preset(CabinetKind::Base, "Base cabinet");
        c.id = id.into();
        c.offset = l(x);
        c.width = l("30");
        r.cabinets.push(c);
    }
    p.rooms[0].runs = vec![r];
    p
}
fn ids() -> Vec<String> {
    vec!["b".into(), "a".into()]
}
fn facts(s: &Session) -> serde_json::Value {
    serde_json::json!([
        s.project().progress,
        s.project().build_history,
        s.project().material_records,
        s.project().workshop_handoff
    ])
}
#[test]
fn two_copies_keep_exact_sizes_unique_ids_and_names_and_are_one_undo_step() {
    let mut s = Session::new(fixture("120"));
    let before = s.project().clone();
    let (preview, copies) = s.preview_duplicate_cabinets(&ids()).unwrap();
    assert_eq!(copies.len(), 2);
    assert_eq!(s.project(), &before);
    assert_eq!(
        preview.project().cabinet(&copies[0]).unwrap().2.offset,
        l("60")
    );
    assert_eq!(
        preview.project().cabinet(&copies[1]).unwrap().2.offset,
        l("90")
    );
    s.apply(preview).unwrap();
    let run = &s.project().rooms[0].runs[0];
    assert_eq!(run.cabinets.len(), 4);
    assert_ne!(run.cabinets[2].name, run.cabinets[3].name);
    for (source, copy) in ["a", "b"].iter().zip(&copies) {
        let original = s.project().cabinet(source).unwrap().2;
        assert_eq!(original, before.cabinet(source).unwrap().2);
        let c = s.project().cabinet(copy).unwrap().2;
        assert_eq!(
            (c.width, c.height, c.depth),
            (original.width, original.height, original.depth)
        );
        assert_ne!(c.sections[0].id, original.sections[0].id);
        assert_ne!(
            c.sections[0].fronts[0].id,
            original.sections[0].fronts[0].id
        );
        let base = run
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|b| b.members == [copy.clone()])
            .unwrap();
        assert_eq!(base.part_prefix, *copy);
    }
    persistence::validate_references(s.project()).unwrap();
    let encoded = serde_json::to_string(s.project()).unwrap();
    assert_eq!(persistence::parse_project(&encoded).unwrap(), *s.project());
    assert!(s.undo());
    assert!(!s.can_undo());
    let mut restored = s.project().clone();
    restored.revision = before.revision;
    assert_eq!(restored, before);
    assert!(s.redo());
    assert!(copies.iter().all(|id| s.project().cabinet(id).is_some()));
}
#[test]
fn second_copy_failure_discards_the_whole_batch() {
    let s = Session::new(fixture("90"));
    let before = s.project().clone();
    let error = s.preview_duplicate_cabinets(&ids()).unwrap_err();
    assert!(error.contains("No copies were added"));
    assert_eq!(s.project(), &before);
    assert!(!s.can_undo());
}
#[test]
fn duplicate_preserves_custom_and_disabled_independent_bases() {
    for enabled in [true, false] {
        let mut p = fixture("120");
        layout::materialize_platforms(&mut p);
        let source = p.rooms[0].runs[0]
            .platform_spans
            .as_mut()
            .unwrap()
            .iter_mut()
            .find(|b| b.members == ["a"])
            .unwrap();
        source.platform.enabled = enabled;
        source.platform.height = l("5");
        source.depth = l("20");
        let source = source.clone();
        let s = Session::new(p);
        let (preview, copies) = s.preview_duplicate_cabinets(&["a".into()]).unwrap();
        let p = preview.project();
        let c = p.cabinet(&copies[0]).unwrap().2;
        let base = p.rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|b| b.members == copies)
            .unwrap();
        assert_eq!(base.platform, source.platform);
        assert_eq!((base.width, base.depth), (source.width, source.depth));
        assert_eq!(base.offset, source.offset + c.offset);
        assert_ne!(base.id, source.id);
        assert_eq!(base.part_prefix, copies[0]);
    }
}
#[test]
fn copied_sink_keeps_specs_but_requires_new_installation_approval() {
    let mut p = fixture("144");
    let c = p.cabinet_mut("a").unwrap();
    c.sinks.push(defaults::example_sink(l("16"), l("12")));
    let sink = &mut c.sinks[0];
    sink.installation_verified = true;
    sink.source = "Manufacturer data".into();
    sink.apron = Some(ApronSpec {
        opening_width: l("27"),
        opening_height: l("8"),
        remove_front_stretcher: false,
        verified: true,
    });
    sink.support = Some(SinkSupport {
        material_id: "ply34".into(),
        width: l("2"),
        thickness: l("3/4"),
        elevation: l("20"),
        verified: true,
        notes: "Approved product support".into(),
    });
    let s = Session::new(p);
    let (preview, copies) = s.preview_duplicate_cabinets(&["a".into()]).unwrap();
    let original = &s.project().cabinet("a").unwrap().2.sinks[0];
    let copy = &preview.project().cabinet(&copies[0]).unwrap().2.sinks[0];
    assert_ne!(copy.id, original.id);
    assert_eq!(copy.source, original.source);
    assert_eq!((copy.width, copy.depth), (original.width, original.depth));
    assert!(!copy.installation_verified);
    assert!(!copy.apron.as_ref().unwrap().verified);
    assert!(!copy.support.as_ref().unwrap().verified);
    assert!(original.installation_verified);
}
#[test]
fn batch_delete_keeps_gaps_neighbor_bases_and_recorded_work_and_can_undo_once() {
    let mut p = fixture("180");
    let mut neighbor = Cabinet::preset(CabinetKind::Base, "Neighbor");
    neighbor.id = "neighbor".into();
    neighbor.width = l("30");
    neighbor.offset = l("120");
    p.rooms[0].runs[0].cabinets.push(neighbor);
    let mut s = Session::new(p);
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "a" && p.ready)
        .unwrap()
        .id
        .clone();
    s.mark_progress(&part, BuildState::Cut).unwrap();
    s.record_handoff().unwrap();
    let before = s.project().clone();
    let physical = facts(&s);
    let preview = s.preview_delete_cabinets(&ids()).unwrap();
    assert!(!preview.impacts().is_empty());
    s.apply(preview).unwrap();
    assert!(s.project().cabinet("a").is_none());
    assert!(s.project().cabinet("b").is_none());
    assert_eq!(s.project().cabinet("neighbor").unwrap().2.offset, l("120"));
    assert_eq!(facts(&s)[0], physical[0]);
    assert_eq!(facts(&s)[2], physical[2]);
    assert_eq!(facts(&s)[3], physical[3]);
    assert!(
        s.project().rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .all(|b| b.members == ["neighbor"])
    );
    assert!(s.undo());
    for id in ["a", "b", "neighbor"] {
        assert_eq!(
            s.project().cabinet(id).unwrap().2,
            before.cabinet(id).unwrap().2
        );
    }
}
#[test]
fn invalid_context_or_linked_assemblies_reject_the_entire_selection() {
    let p = fixture("180");
    let (p, bookcase) = sawdraft::bookcase::add(&p, "wall", 0, l("60"), l("30"), None).unwrap();
    let s = Session::new(p);
    let before = s.project().clone();
    for selection in [vec![], vec!["missing".into()], vec!["a".into(), bookcase]] {
        assert!(s.preview_duplicate_cabinets(&selection).is_err());
        assert!(s.preview_delete_cabinets(&selection).is_err());
        assert_eq!(s.project(), &before);
    }
    let mut p = fixture("180");
    let mut other = Run::new("Other wall", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Base, "Other");
    c.id = "other".into();
    other.cabinets.push(c);
    p.rooms[0].runs.push(other);
    let s = Session::new(p);
    assert!(
        s.preview_duplicate_cabinets(&["a".into(), "other".into()])
            .unwrap_err()
            .contains("one wall")
    );
}
#[test]
fn repeated_ids_copy_once_and_stale_batch_previews_cannot_apply() {
    let mut s = Session::new(fixture("180"));
    let (preview, copies) = s
        .preview_duplicate_cabinets(&["a".into(), "a".into()])
        .unwrap();
    assert_eq!(copies.len(), 1);
    let mut renamed = s.project().clone();
    renamed.name = "Changed after review".into();
    s.apply(s.preview_project(renamed)).unwrap();
    let accepted = s.project().clone();
    assert!(s.apply(preview).unwrap_err().contains("out of date"));
    assert_eq!(s.project(), &accepted);
}

#[test]
fn explicit_absence_of_a_base_does_not_grow_a_new_default_base_on_copy() {
    let mut p = fixture("120");
    p.rooms[0].runs[0].platform_spans = Some(vec![]);
    let mut s = Session::new(p);
    let before = s.project().clone();
    let (preview, copies) = s.preview_duplicate_cabinets(&ids()).unwrap();
    for id in &copies {
        assert!(
            sawdraft::placement::effective_platform(
                &preview.project().rooms[0].runs[0],
                preview.project().cabinet(id).unwrap().2
            )
            .is_none_or(|base| !base.enabled)
        );
        assert!(
            !preview
                .design()
                .parts
                .iter()
                .any(|part| &part.cabinet_id == id && part.role == "platform")
        );
    }
    s.apply(preview).unwrap();
    for id in ["a", "b"] {
        assert_eq!(
            s.project().cabinet(id).unwrap().2,
            before.cabinet(id).unwrap().2
        );
    }
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    assert!(s.undo());
    assert!(
        s.project().rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .is_empty()
    );
    assert!(s.redo());
    for id in copies {
        assert!(
            !s.design()
                .parts
                .iter()
                .any(|part| part.cabinet_id == id && part.role == "platform")
        );
    }
}
#[test]
fn a_legacy_shared_base_uses_its_custom_settings_for_each_new_independent_copy() {
    let mut p = fixture("120");
    layout::materialize_platforms(&mut p);
    let spans = p.rooms[0].runs[0].platform_spans.as_mut().unwrap();
    let mut shared = spans[0].clone();
    shared.members = vec!["a".into(), "b".into()];
    shared.platform.height = l("5");
    shared.platform.setback = l("3");
    *spans = vec![shared.clone()];
    let s = Session::new(p);
    let (preview, copies) = s.preview_duplicate_cabinets(&ids()).unwrap();
    for id in copies {
        let span = preview.project().rooms[0].runs[0]
            .platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.members == [id.clone()])
            .unwrap();
        assert_eq!(span.platform, shared.platform);
        assert_eq!(span.width, l("30"));
        assert_eq!(span.part_prefix, id);
    }
}
