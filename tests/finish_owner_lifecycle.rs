//! Issue #85: finish intent belongs to stable physical members, while inherited
//! finish context follows the logical owner and a raised case's base is separate.
use sawdraft::{
    application::{ChangePreview, Session},
    bookcase, defaults, full_height, layout,
    measure::Length,
    model::*,
    persistence,
};
use std::collections::BTreeSet;

fn n(value: &str) -> Length {
    value.parse().unwrap()
}

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].ceiling = n("108");
    p.rooms[0].width = n("300");
    let mut r = Run::new("Library", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("240");
    r.fitting_allowance = Length::ZERO;
    r.external_top_thickness = n("1");
    let mut base = Cabinet::preset(CabinetKind::Base, "Independent support");
    base.id = "base".into();
    base.offset = n("12");
    base.width = n("36");
    base.height = n("35");
    base.depth = n("24");
    r.cabinets.push(base);
    p.rooms[0].runs = vec![r];
    for (id, actual) in [("oak-finish", n("1/4")), ("maple-finish", n("7/32"))] {
        let mut stock = p.material("ply14").unwrap().clone();
        stock.id = id.into();
        stock.name = id.into();
        stock.thickness = actual;
        p.materials.push(stock);
    }
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: n("1/8"),
    });
    p
}

fn intent(material: Option<&str>, flip: bool) -> CabinetFinishPanels {
    CabinetFinishPanels {
        material: material.map(|id| PlywoodChoice::MaterialId(id.into())),
        faces: FinishPanelFaces {
            left: if flip {
                FinishFaceMode::LeaveUncovered
            } else {
                FinishFaceMode::Cover
            },
            right: if flip {
                FinishFaceMode::Cover
            } else {
                FinishFaceMode::LeaveUncovered
            },
            back: FinishFaceMode::Auto,
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::Cover,
            left: FinishFaceMode::LeaveUncovered,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn accept(s: &mut Session, preview: ChangePreview) {
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    // Inspect the prepared candidate before apply can recalculate the design.
    let project = preview.project().rooms.clone();
    let parts = serde_json::to_value(&preview.design().parts).unwrap();
    s.apply(preview).unwrap();
    let report = s.report_source();
    assert_eq!(report.project().rooms, project);
    assert_eq!(serde_json::to_value(&report.design().parts).unwrap(), parts);
    persistence::validate_references(report.project()).unwrap();
}

fn raised() -> (Session, Vec<String>) {
    let (mut p, root) =
        bookcase::add(&fixture(), "wall", 0, n("12"), n("36"), Some("base")).unwrap();
    p.cutting.max_panel_length = n("40");
    let mut p = bookcase::split(&p, &root).unwrap();
    let ids = bookcase::group(&p, &root).unwrap().2.columns[0]
        .modules
        .clone();
    assert_eq!(ids.len(), 2);
    p.cabinet_mut(&ids[0]).unwrap().finish_panels = Some(intent(Some("oak-finish"), false));
    p.cabinet_mut(&ids[1]).unwrap().finish_panels = Some(intent(None, true));
    p.cabinet_mut("base").unwrap().finish_panels = Some(intent(Some("maple-finish"), false));
    (Session::new(p), ids)
}

fn assert_panel(s: &Session, owner: &str, face: &str, material: &str) {
    let report = s.report_source();
    let part = report
        .design()
        .parts
        .iter()
        .find(|p| p.id == format!("{owner}/finish-{face}"))
        .unwrap();
    assert_eq!(part.material_id, material);
    assert_eq!(
        part.thickness,
        report.project().material(material).unwrap().thickness
    );
}

#[test]
fn raised_resize_retains_member_modes_owner_material_and_independent_base() {
    let (mut s, ids) = raised();
    let before = s.project().clone();
    let resized = bookcase::configure(
        s.project(),
        &ids[1],
        n("36"),
        n("12"),
        Some(n("60")),
        Some("base".into()),
        true,
    )
    .unwrap();
    let preview = s.preview_project(resized);
    assert_eq!(
        bookcase::group(preview.project(), &ids[0])
            .unwrap()
            .2
            .columns[0]
            .modules,
        ids
    );
    for id in ids.iter().map(String::as_str).chain(["base"]) {
        assert_eq!(
            preview.project().cabinet(id).unwrap().2.finish_panels,
            before.cabinet(id).unwrap().2.finish_panels
        );
    }
    accept(&mut s, preview);
    assert_panel(&s, &ids[0], "left", "oak-finish");
    assert_panel(&s, &ids[1], "right", "oak-finish");
    assert_panel(&s, "base", "left", "maple-finish");
    assert!(
        s.report_source()
            .design()
            .parts
            .iter()
            .all(|p| !ids.contains(&p.cabinet_id) || p.role != "kick-finish-panel")
    );
}

#[test]
fn raised_duplicate_renews_members_bases_and_parts_without_copying_work() {
    let (mut s, ids) = raised();
    // Verify the fixture's construction before recording real work on a skin.
    let verified =
        bookcase::set_verification(s.project(), &ids[0], "Tested fixture assembly".into(), true)
            .unwrap();
    let preview = s.preview_project(verified);
    accept(&mut s, preview);
    let part = format!("{}/finish-left", ids[0]);
    s.mark_progress(&part, BuildState::Cut).unwrap();
    let before = s.project().clone();
    let old_parts: BTreeSet<_> = s.design().parts.iter().map(|p| p.id.clone()).collect();
    let (copy, root) = bookcase::duplicate(s.project(), &ids[1]).unwrap();
    let preview = s.preview_project(copy);
    let (_, run, group, cabinet) = bookcase::group(preview.project(), &root).unwrap();
    let copied_ids = group.columns[0].modules.clone();
    let base = cabinet
        .bookcase
        .as_ref()
        .unwrap()
        .base_cabinet_id
        .clone()
        .unwrap();
    assert_ne!(base, "base");
    for (old, new) in ids
        .iter()
        .map(String::as_str)
        .zip(copied_ids.iter().map(String::as_str))
        .chain(std::iter::once(("base", base.as_str())))
    {
        assert_ne!(old, new);
        assert_eq!(
            preview.project().cabinet(new).unwrap().2.finish_panels,
            before.cabinet(old).unwrap().2.finish_panels
        );
    }
    let old_platform = before.rooms[0].runs[0]
        .platform_spans
        .as_ref()
        .unwrap()
        .iter()
        .find(|span| span.members.iter().any(|id| id == "base"))
        .unwrap();
    let new_platform = run
        .platform_spans
        .as_ref()
        .unwrap()
        .iter()
        .find(|span| span.members.contains(&base))
        .unwrap();
    assert_ne!(old_platform.id, new_platform.id);
    for part in preview
        .design()
        .parts
        .iter()
        .filter(|p| copied_ids.contains(&p.cabinet_id) || p.cabinet_id == base)
    {
        assert!(!old_parts.contains(&part.id));
        assert!(!preview.project().progress.contains_key(&part.id));
    }
    accept(&mut s, preview);
    for id in ids.iter().map(String::as_str).chain(["base"]) {
        assert_eq!(
            s.project().cabinet(id).unwrap().2,
            before.cabinet(id).unwrap().2
        );
    }
    assert_eq!(s.project().progress, before.progress);
    assert_panel(&s, &copied_ids[1], "right", "oak-finish");
    assert_panel(&s, &base, "left", "maple-finish");
}

#[test]
fn member_export_import_pins_context_and_remaps_conflicting_direct_stock() {
    let (source, ids) = raised();
    let before = source.project().clone();
    let doc = persistence::cabinet_document(&before, &ids[1]).unwrap();
    let exported = doc.cabinet.finish_panels.as_ref().unwrap();
    assert_eq!(
        exported.faces,
        before
            .cabinet(&ids[1])
            .unwrap()
            .2
            .finish_panels
            .as_ref()
            .unwrap()
            .faces
    );
    assert_eq!(
        exported.material,
        Some(PlywoodChoice::MaterialId("oak-finish".into()))
    );
    assert_eq!(exported.enabled, Some(true));
    assert_eq!(exported.trim_allowance, Some(n("1/8")));
    let mut target = fixture();
    target
        .materials
        .iter_mut()
        .find(|m| m.id == "oak-finish")
        .unwrap()
        .thickness = n("3/4");
    target.finish_panels.as_mut().unwrap().enabled = false;
    target.rooms[0].runs[0].cabinets.clear();
    let room = target.rooms[0].id.clone();
    let mut s = Session::new(target);
    let preview = s
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room, "wall")
        .unwrap();
    let imported = &preview.project().rooms[0].runs[0].cabinets[0];
    let id = imported.id.clone();
    assert_ne!(id, ids[1]);
    let finish = imported.finish_panels.as_ref().unwrap();
    assert_eq!(finish.faces, exported.faces);
    assert_eq!(finish.base_faces, exported.base_faces);
    assert_eq!(finish.enabled, exported.enabled);
    assert_eq!(finish.trim_allowance, exported.trim_allowance);
    let source_parts: BTreeSet<_> = source.design().parts.iter().map(|p| &p.id).collect();
    assert!(
        preview
            .design()
            .parts
            .iter()
            .all(|p| !source_parts.contains(&p.id))
    );
    assert!(preview.project().progress.is_empty());
    let Some(PlywoodChoice::MaterialId(material)) = &finish.material else {
        panic!("lost stock reference")
    };
    let material = material.clone();
    assert_ne!(material, "oak-finish");
    let mut remapped = preview.project().material(&material).unwrap().clone();
    remapped.id = "oak-finish".into();
    assert_eq!(&remapped, before.material("oak-finish").unwrap());
    accept(&mut s, preview);
    assert_panel(&s, &id, "right", &material);
    assert_eq!(source.project(), &before);
}

#[test]
fn count_shrink_regrow_undo_and_owned_reopen_preserve_intent_and_history() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets.clear();
    // Establish the assembly away from the wall edge before opting into finish.
    p.finish_panels.as_mut().unwrap().enabled = false;
    let gap = layout::gaps(&p, "wall", 0, Length::ZERO, n("35"))[0].clone();
    let (mut p, root) = full_height::add(&p, &gap, &full_height::Options::default()).unwrap();
    p = layout::move_or_reorder_item(&p, &root, n("12")).unwrap();
    p.finish_panels.as_mut().unwrap().enabled = true;
    let ids = full_height::group(&p, &root).unwrap().2.columns[0]
        .modules
        .clone();
    p.cabinet_mut(&root).unwrap().finish_panels = Some(intent(Some("oak-finish"), false));
    for id in &ids[1..] {
        p.cabinet_mut(id).unwrap().finish_panels = Some(intent(None, true));
    }
    p.rooms[0].runs[0].built_ins[0].construction_verified = true;
    p.rooms[0].runs[0].built_ins[0].source = "Test fixture construction".into();
    let mut s = Session::new(p);
    let cut = format!("{}/finish-right", ids[2]);
    s.mark_progress(&cut, BuildState::Cut).unwrap();
    s.mark_progress(&cut, BuildState::Assembled).unwrap();
    let progress = s.project().progress.clone();
    let original = s.project().rooms.clone();
    let next = full_height::configure(s.project(), &root, 3, 1, n("8")).unwrap();
    let preview = s.preview_project(next);
    assert!(preview.project().cabinet(&ids[2]).is_none());
    assert!(
        preview
            .impacts()
            .iter()
            .any(|i| i.part_id == cut && i.after.is_none())
    );
    assert!(
        !preview
            .design()
            .parts
            .iter()
            .any(|p| p.cabinet_id == ids[2])
    );
    accept(&mut s, preview);
    assert_eq!(s.project().progress, progress);
    assert!(
        s.project()
            .build_history
            .iter()
            .any(|h| h.part_id == cut && h.after.is_none())
    );
    assert!(s.undo());
    assert_eq!(s.project().rooms, original);
    assert_eq!(s.project().progress, progress);
    assert!(s.redo());
    let next = full_height::configure(s.project(), &root, 3, 2, n("8")).unwrap();
    let preview = s.preview_project(next);
    let members = full_height::group(preview.project(), &root)
        .unwrap()
        .2
        .columns[0]
        .modules
        .clone();
    assert_eq!(members[..2], ids[..2]);
    assert_ne!(members[2], ids[2]);
    assert!(
        preview
            .project()
            .cabinet(&members[2])
            .unwrap()
            .2
            .finish_panels
            .is_none()
    );
    for id in &ids[..2] {
        assert_eq!(
            preview.project().cabinet(id).unwrap().2.finish_panels,
            original[0].runs[0]
                .cabinets
                .iter()
                .find(|c| &c.id == id)
                .unwrap()
                .finish_panels
        );
    }
    assert!(
        preview
            .design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == members[2])
            .all(|p| !preview.project().progress.contains_key(&p.id))
    );
    accept(&mut s, preview);
    assert_panel(&s, &members[1], "right", "oak-finish");
    let dir = std::env::temp_dir().join(format!("finish-owner-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("owned.json");
    s.save_as(&path).unwrap();
    let expected = s.report_source();
    drop(s);
    let reopened = Session::open_owned(&path).unwrap();
    assert_eq!(reopened.report_source().project(), expected.project());
    assert_eq!(
        serde_json::to_value(&reopened.report_source().design().parts).unwrap(),
        serde_json::to_value(&expected.design().parts).unwrap()
    );
    assert_eq!(reopened.project().progress, progress);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}
