//! #86: accepted layout edits refresh Auto from settled structural geometry.
//! Exercise the GUI's Session boundary, then capture its immutable report source.
use sawdraft::{
    application::{ChangePreview, ReportSource, Session},
    defaults, layout,
    measure::Length,
    model::*,
    placement, planning,
};
use std::collections::BTreeSet;

fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn cabinet(id: &str, x: &str, kind: CabinetKind) -> Cabinet {
    let mut c = Cabinet::preset(kind, id);
    c.id = id.into();
    c.offset = n(x);
    c.width = n("30");
    c.height = n(if kind == CabinetKind::Upper {
        "30"
    } else {
        "34"
    });
    c.depth = n("24 3/4");
    c.mount_height = n("54");
    c.mounting_fasteners = Some(4);
    c.surfaces.left = Surface::Unfinished;
    c.surfaces.right = Surface::Unfinished;
    c.surfaces.back = Surface::Unfinished;
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    c
}

fn fixture(cabinets: Vec<Cabinet>) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("400");
    p.rooms[0].depth = n("400");
    p.rooms[0].ceiling = n("108");
    p.rooms[0].obstacles.clear();
    let mut r = Run::new("Auto wall", RunKind::Wall);
    r.id = "wall".into();
    r.x = Length::ZERO;
    r.y = Length::ZERO;
    r.length = n("180");
    r.auto_upper_height = false;
    r.fitting_allowance = Length::ZERO;
    r.platform.height = n("4");
    r.platform.setback = n("4");
    r.cabinets = cabinets;
    p.rooms[0].runs = vec![r];
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    let mut stock = p.material("ply14").unwrap().clone();
    stock.id = "auto-quarter".into();
    stock.name = "Measured quarter-inch finish".into();
    stock.thickness = n("1/4");
    stock.rough_thickness = n("1/4");
    p.materials.push(stock);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("auto-quarter".into()),
        trim_allowance: n("1/8"),
    });
    layout::materialize_platforms(&mut p);
    p
}

fn modes(left: FinishFaceMode, right: FinishFaceMode) -> CabinetFinishPanels {
    CabinetFinishPanels {
        faces: FinishPanelFaces {
            left,
            right,
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: FinishFaceMode::LeaveUncovered,
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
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
    s.validate_change(&preview).unwrap();
    let rooms = preview.project().rooms.clone();
    let parts = serde_json::to_value(&preview.design().parts).unwrap();
    s.apply(preview).unwrap();
    let captured = s.report_source();
    assert_eq!(captured.project().rooms, rooms);
    assert_eq!(
        serde_json::to_value(&captured.design().parts).unwrap(),
        parts
    );
    assert!(
        !captured.calculations_ready(),
        "refresh must not run the cutting optimizer"
    );
}

fn apply(s: &mut Session, p: Project) {
    let before = s.project().clone();
    let preview = s.preview_project(p);
    assert_eq!(
        s.project(),
        &before,
        "preparing a draft mutated accepted state"
    );
    accept(s, preview);
}

fn enable(s: &mut Session) {
    let mut p = s.project().clone();
    p.finish_panels.as_mut().unwrap().enabled = true;
    apply(s, p);
}

fn face_id(owner: &str, face: &str, kick: bool) -> String {
    if kick {
        format!("{owner}/platform/{owner}/finish-{face}")
    } else {
        format!("{owner}/finish-{face}")
    }
}

fn panel(r: &ReportSource, owner: &str, face: &str, kick: bool, present: bool) {
    let id = face_id(owner, face, kick);
    let parts: Vec<_> = r.design().parts.iter().filter(|p| p.id == id).collect();
    assert_eq!(
        parts.len(),
        usize::from(present),
        "Auto refresh must resolve {id} from current structural exposure"
    );
    if let Some(p) = parts.first() {
        assert_eq!(p.quantity, 1);
        assert_eq!(p.material_id, "auto-quarter");
        assert_eq!(p.thickness, n("1/4"));
        assert_eq!(
            p.width - p.finished_width,
            n("1/4"),
            "one eighth on each edge, once"
        );
        assert_eq!(p.length - p.finished_length, n("1/4"));
    }
}

fn part<'a>(r: &'a ReportSource, id: &str) -> &'a Part {
    r.design().parts.iter().find(|p| p.id == id).unwrap()
}

fn reopen(s: &mut Session) -> Session {
    let dir = std::env::temp_dir().join(format!("auto-refresh-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("project.json");
    s.save_as(&path).unwrap();
    let copy = Session::open_copy_owned(&path, &dir.join("reopened.json"), false).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    copy
}

#[test]
fn auto_tracks_move_delete_add_and_partial_neighbor_after_enable() {
    let mut s = Session::new(fixture(vec![
        cabinet("a", "12", CabinetKind::Upper),
        cabinet("b", "42", CabinetKind::Upper),
    ]));
    // Explicit opt-in happens only after this layout has been prepared/accepted.
    apply(
        &mut s,
        fixture(vec![
            cabinet("a", "12", CabinetKind::Upper),
            cabinet("b", "42", CabinetKind::Upper),
        ]),
    );
    let legacy = s.report_source();
    enable(&mut s);
    let initial = s.report_source();
    panel(&initial, "a", "left", false, true);
    panel(&initial, "a", "right", false, false);
    panel(&initial, "b", "left", false, false);
    panel(&initial, "b", "right", false, true);
    panel(&initial, "a", "back", false, true);
    panel(&legacy, "a", "left", false, false);

    let mut p = s.project().clone();
    p.cabinet_mut("b").unwrap().offset = n("84");
    apply(&mut s, p);
    panel(&s.report_source(), "a", "right", false, true);
    panel(&s.report_source(), "b", "left", false, true);
    panel(&initial, "a", "right", false, false); // Captured sources stay immutable.

    let mut p = s.project().clone();
    p.rooms[0].runs[0].cabinets.retain(|c| c.id != "b");
    apply(&mut s, p);
    panel(&s.report_source(), "a", "right", false, true);
    assert!(
        s.report_source()
            .design()
            .parts
            .iter()
            .all(|p| p.cabinet_id != "b")
    );
    let mut p = s.project().clone();
    p.rooms[0].runs[0]
        .cabinets
        .push(cabinet("new", "42", CabinetKind::Upper));
    apply(&mut s, p);
    panel(&s.report_source(), "a", "right", false, false);
    panel(&s.report_source(), "new", "left", false, false);

    // Drafts with a tiny gap or a shorter/shallower neighbor still propose the
    // WHOLE side. They may need fit correction before acceptance because a full
    // rectangular skin can intersect the remaining adjacent body.
    for (offset, height, depth) in [
        ("42 1/64", "30", "24 3/4"),
        ("42", "29", "24 3/4"),
        ("42", "30", "24 47/64"),
        ("42", "30", "24 3/4"),
    ] {
        let mut p = s.project().clone();
        let c = p.cabinet_mut("new").unwrap();
        c.offset = n(offset);
        c.height = n(height);
        c.depth = n(depth);
        let exposed = offset != "42" || height != "30" || depth != "24 3/4";
        let preview = s.preview_project(p);
        let sides: Vec<_> = preview
            .design()
            .parts
            .iter()
            .filter(|p| p.id == "a/finish-right")
            .collect();
        assert_eq!(sides.len(), usize::from(exposed));
        if exposed {
            let side = sides[0];
            assert_eq!(
                [side.finished_width, side.finished_length],
                [n("24"), n("30")]
            );
            assert_eq!([side.width, side.length], [n("24 1/4"), n("30 1/4")]);
        } else {
            accept(&mut s, preview);
        }
    }
}

#[test]
fn explicit_modes_follow_owner_and_return_to_auto_uses_current_exposure() {
    use FinishFaceMode::{Auto, Cover, LeaveUncovered};
    let mut p = fixture(vec![
        cabinet("a", "12", CabinetKind::Upper),
        cabinet("b", "84", CabinetKind::Upper),
    ]);
    p.cabinet_mut("a").unwrap().finish_panels = Some(modes(LeaveUncovered, Auto));
    p.cabinet_mut("b").unwrap().finish_panels = Some(modes(LeaveUncovered, Cover));
    let a_intent = p.cabinet("a").unwrap().2.finish_panels.clone();
    let b_intent = p.cabinet("b").unwrap().2.finish_panels.clone();
    let mut s = Session::new(p);
    enable(&mut s);
    assert_eq!(s.project().cabinet("a").unwrap().2.finish_panels, a_intent);
    assert_eq!(s.project().cabinet("b").unwrap().2.finish_panels, b_intent);
    panel(&s.report_source(), "a", "right", false, true);
    for offset in ["42", "84"] {
        let mut p = s.project().clone();
        p.cabinet_mut("b").unwrap().offset = n(offset);
        p.rooms[0].runs[0].cabinets.reverse();
        apply(&mut s, p);
        let r = s.report_source();
        panel(&r, "a", "left", false, false);
        panel(&r, "a", "right", false, offset == "84");
        panel(&r, "b", "left", false, false);
        panel(&r, "b", "right", false, true);
        assert_eq!(s.project().cabinet("a").unwrap().2.finish_panels, a_intent);
        assert_eq!(s.project().cabinet("b").unwrap().2.finish_panels, b_intent);
    }
    // Explicit Cover still wins over a hidden recommendation in the draft. Fit
    // validation may reject installing it into the neighbor: do not accept it.
    let mut p = s.project().clone();
    p.cabinet_mut("b").unwrap().offset = n("42");
    p.cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .faces
        .right = Cover;
    let preview = s.preview_project(p);
    assert!(
        preview
            .design()
            .parts
            .iter()
            .any(|p| p.id == "a/finish-right")
    );
    drop(preview);
    // Accept Cover while exposed, then return that same owner to Auto in a
    // newly hidden layout. The saved explicit decision must not get stuck.
    let mut p = s.project().clone();
    p.cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .faces
        .right = Cover;
    apply(&mut s, p);
    let mut p = s.project().clone();
    p.cabinet_mut("b").unwrap().offset = n("42");
    p.cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .faces
        .right = Auto;
    apply(&mut s, p);
    panel(&s.report_source(), "a", "right", false, false);
    let mut p = s.project().clone();
    p.cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .faces
        .left = Auto;
    apply(&mut s, p);
    panel(&s.report_source(), "a", "left", false, true);
    assert!(s.undo());
    panel(&s.report_source(), "a", "left", false, false);
    assert!(s.redo());
    let opened = reopen(&mut s);
    assert_eq!(opened.project().rooms, s.project().rooms);
    assert_eq!(opened.project().finish_panels, s.project().finish_panels);
    panel(&opened.report_source(), "a", "left", false, true);
    panel(&opened.report_source(), "b", "right", false, true);
    panel(&opened.report_source(), "b", "left", false, false);
}

#[test]
fn repeated_preparation_of_base_upper_island_and_stack_has_no_geometry_drift() {
    let mut upper = cabinet("stack", "90", CabinetKind::Upper);
    upper.height = n("54");
    let mut p = fixture(vec![cabinet("base", "12", CabinetKind::Base), upper]);
    p = planning::stack_upper(&p, "stack", DoorInfill::Wood).unwrap();
    let stack_ids: Vec<_> = p.rooms[0].runs[0]
        .cabinets
        .iter()
        .filter(|c| c.stack_group.is_some())
        .map(|c| c.id.clone())
        .collect();
    assert_eq!(stack_ids.len(), 2);
    let mut other = p.rooms[0].runs[0].clone();
    other.id = "independent".into();
    other.cabinets = vec![cabinet("other", "42", CabinetKind::Base)];
    other.platform_spans = None;
    let mut island = other.clone();
    island.id = "island".into();
    island.kind = RunKind::Island;
    island.x = n("100");
    island.y = n("100");
    island.row_gap = Length::ZERO;
    let a = cabinet("island-a", "12", CabinetKind::Base);
    let mut b = cabinet("island-b", "138", CabinetKind::Base);
    b.row = 1; // 180 - 138 - 30 = 12: opposing backs really meet.
    island.cabinets = vec![a, b];
    p.rooms[0].runs.extend([other, island]);
    layout::materialize_platforms(&mut p);
    let mut s = Session::new(p);
    let original = s.project().clone();
    enable(&mut s);
    let r = s.report_source();
    panel(&r, "base", "right", false, true); // Other wall cannot hide this.
    for id in ["base", "other", "island-a", "island-b"] {
        for face in ["left", "right"] {
            panel(&r, id, face, false, true);
            panel(&r, id, face, true, true);
        }
        panel(&r, id, "front", true, true);
        let back = !id.starts_with("island-");
        panel(&r, id, "back", false, back);
        panel(&r, id, "back", true, back);
        let (_, run, c) = r.project().cabinet(id).unwrap();
        assert_eq!(
            placement::effective_platform(run, c).unwrap().setback,
            n("4")
        );
        let front = r
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == id && p.role == "platform" && p.name.contains("front rail"))
            .unwrap();
        // Front datum 24 3/4 minus recess 4 minus skin 1/4 minus rail 3/4.
        assert_eq!(front.origin[1], n("19 3/4"));
    }
    for id in stack_ids
        .iter()
        .map(String::as_str)
        .chain(["base", "other"])
    {
        for face in ["left", "right", "back"] {
            panel(&r, id, face, false, true);
        }
        for side in ["left", "right"] {
            assert_eq!(
                part(&r, &format!("{id}/frame-{side}")).finished_width,
                n("1 3/4")
            );
        }
        let (_, run, c) = r.project().cabinet(id).unwrap();
        assert_eq!(c.width, n("30"));
        assert_eq!(placement::envelope(r.project(), run, c).width, n("30 1/2"));
    }
    let ids: BTreeSet<_> = r.design().parts.iter().map(|p| &p.id).collect();
    assert_eq!(
        ids.len(),
        r.design().parts.len(),
        "physical identities must be unique"
    );
    for id in &stack_ids {
        assert!(
            r.design()
                .parts
                .iter()
                .all(|p| p.cabinet_id != *id || p.role != "kick-finish-panel")
        );
        assert_eq!(
            r.project().cabinet(id).unwrap().2.height,
            original.cabinet(id).unwrap().2.height
        );
    }
    let accepted = s.project().clone();
    let parts = serde_json::to_value(&r.design().parts).unwrap();
    for _ in 0..4 {
        let first = s.preview_project(s.project().clone());
        let second = s.preview_project(first.project().clone());
        assert_eq!(first.project(), second.project());
        assert_eq!(serde_json::to_value(&first.design().parts).unwrap(), parts);
        assert_eq!(serde_json::to_value(&second.design().parts).unwrap(), parts);
        accept(&mut s, second);
        assert_eq!(
            s.project(),
            &accepted,
            "no-op preparation must not create revisions or drift"
        );
    }
}

#[test]
fn absent_disabled_legacy_open_cancel_reject_and_undo_preserve_opt_in() {
    for absent in [true, false] {
        let mut p = fixture(vec![cabinet("a", "12", CabinetKind::Upper)]);
        if absent {
            p.finish_panels = None;
        }
        let c = p.cabinet_mut("a").unwrap();
        c.surfaces.left = Surface::PlainPanel;
        c.surfaces.panel_material = Some("ply14".into());
        c.surfaces.right = Surface::FinishedCarcass;
        let mut s = Session::new(p);
        let cut = s
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == "a" && p.role == "case-side" && p.ready)
            .unwrap()
            .id
            .clone();
        s.record_part_quantities(&cut, 1, 0).unwrap();
        let before = s.project().clone();
        let parts = serde_json::to_value(&s.design().parts).unwrap();
        let opened = reopen(&mut s);
        assert_eq!(opened.project(), &before);
        assert_eq!(serde_json::to_value(&opened.design().parts).unwrap(), parts);
        panel(&opened.report_source(), "a", "left", false, false);
        let mut p = s.project().clone();
        p.finish_panels = Some(FinishPanelSettings {
            enabled: true,
            material: PlywoodChoice::MaterialId("auto-quarter".into()),
            trim_allowance: n("1/8"),
        });
        // An explicit conversion removes the legacy applied treatment in the draft.
        p.cabinet_mut("a").unwrap().surfaces.left = Surface::Unfinished;
        p.cabinet_mut("a").unwrap().surfaces.right = Surface::Unfinished;
        let cancel = s.preview_project(p.clone());
        drop(cancel);
        assert_eq!(s.project(), &before);
        assert!(!s.dirty);
        let mut invalid = p.clone();
        invalid.cabinet_mut("a").unwrap().width = n("-1");
        let reject = s.preview_project(invalid);
        assert!(s.apply(reject).is_err());
        assert_eq!(s.project(), &before);
        assert_eq!(serde_json::to_value(&s.design().parts).unwrap(), parts);
        apply(&mut s, p);
        panel(&s.report_source(), "a", "left", false, true);
        assert_eq!(s.project().progress, before.progress);
        assert!(s.undo());
        assert_eq!(s.project().rooms, before.rooms);
        assert_eq!(s.project().finish_panels, before.finish_panels);
        assert_eq!(s.project().progress, before.progress);
        assert_eq!(serde_json::to_value(&s.design().parts).unwrap(), parts);
        let reopened = reopen(&mut s);
        assert_eq!(reopened.project().finish_panels, before.finish_panels);
        assert_eq!(reopened.project().progress, before.progress);
        panel(&reopened.report_source(), "a", "left", false, false);
    }
}

#[test]
fn started_auto_skin_stile_and_base_changes_are_reviewed_and_keep_physical_work() {
    use FinishFaceMode::{Auto, Cover, LeaveUncovered};
    let mut p = fixture(vec![
        cabinet("a", "12", CabinetKind::Base),
        cabinet("b", "84", CabinetKind::Base),
    ]);
    p.finish_panels.as_mut().unwrap().enabled = true;
    let mut selected = modes(LeaveUncovered, Cover);
    selected.base_faces.front = Cover;
    selected.base_faces.right = Cover;
    p.cabinet_mut("a").unwrap().finish_panels = Some(selected);
    p.cabinet_mut("b").unwrap().finish_panels = Some(modes(LeaveUncovered, LeaveUncovered));
    let mut s = Session::new(p);
    let rail = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "a" && p.role == "platform" && p.name.contains("front rail"))
        .unwrap()
        .id
        .clone();
    let started = [
        "a/finish-right".to_string(),
        "a/frame-right".into(),
        face_id("a", "right", true),
        face_id("a", "front", true),
        rail,
    ];
    for id in &started {
        s.record_part_quantities(id, 1, 0).unwrap();
    }
    let progress = s.project().progress.clone();
    let before = s.report_source();
    let mut p = s.project().clone();
    let modes = p.cabinet_mut("a").unwrap().finish_panels.as_mut().unwrap();
    modes.faces.right = Auto;
    modes.base_faces.front = Auto;
    modes.base_faces.right = Auto;
    let preview = s.preview_project(p);
    assert!(
        preview
            .design()
            .parts
            .iter()
            .any(|p| p.id == "a/finish-right"),
        "returning an exposed started face to Auto must retain its physical panel"
    );
    assert!(
        preview.impacts().is_empty(),
        "unchanged effective geometry must not supersede started work"
    );
    accept(&mut s, preview);
    assert_eq!(
        serde_json::to_value(&s.design().parts).unwrap(),
        serde_json::to_value(&before.design().parts).unwrap()
    );

    let accepted = s.project().clone();
    let mut p = accepted.clone();
    p.cabinet_mut("a").unwrap().width = n("31");
    p.cabinet_mut("b").unwrap().offset = n("43");
    let preview = s.preview_project(p.clone());
    let removed = ["a/finish-right".to_string(), face_id("a", "right", true)];
    for id in &started {
        let impact = preview
            .impacts()
            .iter()
            .find(|i| i.part_id == *id)
            .expect("each changed started skin, stile and base must be reviewed");
        assert_eq!(impact.state, BuildState::Cut);
        assert_eq!(impact.after.is_none(), removed.contains(id));
    }
    drop(preview); // Cancel the physical change review.
    assert_eq!(s.project(), &accepted);
    assert_eq!(s.project().progress, progress);
    apply(&mut s, p);
    let r = s.report_source();
    panel(&r, "a", "right", false, false);
    panel(&r, "a", "right", true, false);
    panel(&r, "a", "front", true, true);
    assert_eq!(part(&r, "a/frame-right").finished_width, n("1 1/2"));
    assert_eq!(s.project().progress, progress);
    for id in &started {
        let history = s
            .project()
            .build_history
            .iter()
            .find(|h| h.part_id == *id)
            .unwrap();
        assert_eq!(history.cut_quantity, Some(1));
        assert_eq!(history.assembled_quantity, Some(0));
        assert_eq!(history.after.is_none(), removed.contains(id));
    }
    let history = s.project().build_history.clone();
    assert!(s.undo());
    panel(&s.report_source(), "a", "right", false, true);
    assert_eq!(s.project().progress, progress);
    assert!(s.redo());
    assert_eq!(s.project().progress, progress);
    assert_eq!(s.project().build_history, history);
    let opened = reopen(&mut s);
    assert_eq!(opened.project().progress, progress);
    assert_eq!(opened.project().build_history, history);
    assert_eq!(
        serde_json::to_value(&opened.design().parts).unwrap(),
        serde_json::to_value(&s.design().parts).unwrap()
    );
}
