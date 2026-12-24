//! Issue #53: accepted individual selections, not construction-profile clones.
//!
//! Required new Session interface (both return Result<ChangePreview, String>):
//! preview_replace_cabinet_plywood(id: &str, family: Option<&str>) replaces ALL
//! selections on the logical owner; None resets the whole selection.
//! preview_cabinet_plywood_role(id: &str, role: MaterialRole, family: Option<&str>)
//! edits/resets only that role. Both are read-only until Session::apply.
#[path = "support/type_plywood.rs"]
mod support;

use sawdraft::{
    application::Session,
    bookcase,
    construction::{EffectiveConstruction, MaterialRole, PlywoodSource},
    cutting, estimate, layout,
    model::*,
    persistence, project_work,
};
use serde_json::json;
use support::*;

fn replace(s: &mut Session, id: &str, family: Option<&str>) {
    let preview = s.preview_replace_cabinet_plywood(id, family).unwrap();
    assert!(preview.blocking_errors().is_empty());
    s.apply(preview).unwrap();
}
fn role(s: &mut Session, id: &str, role: MaterialRole, family: Option<&str>) {
    let preview = s.preview_cabinet_plywood_role(id, role, family).unwrap();
    assert!(preview.blocking_errors().is_empty());
    s.apply(preview).unwrap();
}
fn source(s: &Session, id: &str, role: MaterialRole, expected: PlywoodSource) {
    let view = s
        .project()
        .construction(s.project().cabinet(id).unwrap().2)
        .unwrap();
    assert_eq!(view.material_source(role), expected, "{id}/{role:?}");
}
fn saved_roundtrip(s: &Session) -> Project {
    let path = std::env::temp_dir().join(format!("cabinet-override-{}.json", uuid::Uuid::new_v4()));
    persistence::save_project(s.project(), &path).unwrap();
    let loaded = persistence::load_project(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(&loaded, s.project());
    loaded
}
fn assert_unpinned(s: &Session, id: &str) {
    assert!(
        s.project()
            .cabinet(id)
            .unwrap()
            .2
            .plywood_context
            .is_empty()
    );
    // Sparse general field: no imposed spelling, but reset must restore the
    // serialized cabinet to its pre-selection shape (checked by callers).
}

#[test]
fn matching_parent_general_and_back_only_choices_remain_explicit_until_reset() {
    let f = fixture();
    let mut s = Session::new(selected(&f.project, json!({"base":{"general":"birch"}})));
    let original = s.project().clone();
    replace(&mut s, "drawers", Some("birch"));
    role(&mut s, "doors", MaterialRole::Back, Some("birch"));
    assert_unpinned(&s, "drawers"); // A general selection is not six role pins.
    assert_eq!(
        s.project()
            .cabinet("doors")
            .unwrap()
            .2
            .plywood_context
            .len(),
        1
    );
    source(&s, "drawers", MaterialRole::Case, PlywoodSource::Cabinet);
    source(&s, "doors", MaterialRole::Back, PlywoodSource::Cabinet);
    s = Session::new(saved_roundtrip(&s));
    for family in ["walnut", "maple"] {
        let candidate = selected(s.project(), json!({"base":{"general":family}}));
        let preview = s.preview_project(candidate);
        let counts = preview.plywood_type_counts(PlywoodCabinetType::Base);
        // Three base owners: support inherits all, doors inherits all but back,
        // drawers is wholly explicit. Partial exceptions count in both columns.
        assert_eq!((counts.affected, counts.exceptions), (2, 2));
        s.apply(preview).unwrap();
        assert_role(&s, "drawers", MaterialRole::Case, "birch-34");
        assert_role(&s, "drawers", MaterialRole::Drawer, "birch-58");
        assert_role(&s, "drawers", MaterialRole::DrawerBottom, "birch-14");
        assert_role(&s, "doors", MaterialRole::Back, "birch-14");
        assert_role(&s, "doors", MaterialRole::Case, &format!("{family}-34"));
        assert_role(&s, "support", MaterialRole::Back, &format!("{family}-14"));
    }
    role(&mut s, "drawers", MaterialRole::Back, Some("oak"));
    role(&mut s, "drawers", MaterialRole::Back, None);
    assert_role(&s, "drawers", MaterialRole::Back, "birch-14");
    source(&s, "drawers", MaterialRole::Back, PlywoodSource::Cabinet);
    role(&mut s, "doors", MaterialRole::Back, None);
    assert_role(&s, "doors", MaterialRole::Back, "maple-14");
    source(
        &s,
        "doors",
        MaterialRole::Back,
        PlywoodSource::CabinetType(PlywoodCabinetType::Base),
    );
    // Whole reset clears both general and a subsequently added role exception.
    role(&mut s, "drawers", MaterialRole::Back, Some("oak"));
    replace(&mut s, "drawers", None);
    assert_role(&s, "drawers", MaterialRole::Case, "maple-34");
    assert_role(&s, "drawers", MaterialRole::Back, "maple-14");
    assert_eq!(
        s.project().cabinet("drawers").unwrap().2,
        original.cabinet("drawers").unwrap().2
    );
    assert_eq!(
        s.project().cabinet("doors").unwrap().2,
        original.cabinet("doors").unwrap().2
    );
    assert_eq!(s.project().profiles, original.profiles);
    apply(&mut s, serde_json::Value::Null);
    let mut next = s.project().clone();
    next.plywood_defaults.as_mut().unwrap().general = Some("oak".into());
    s.apply(s.preview_project(next)).unwrap();
    assert_role(&s, "drawers", MaterialRole::Case, "oak-34");
    assert_role(&s, "doors", MaterialRole::Back, "oak-14");
}

#[test]
fn imported_all_role_pins_are_replaced_but_role_edits_are_narrow() {
    let f = fixture();
    let document = persistence::cabinet_document(&f.project, "doors").unwrap();
    let mut p = f.project.clone();
    let mut run = Run::new("Import destination", RunKind::Wall);
    run.id = "imports".into();
    run.length = l("100");
    p.rooms[0].runs = vec![run];
    p.plywood_defaults.as_mut().unwrap().general = Some("maple".into());
    let room = p.rooms[0].id.clone();
    let mut s = Session::new(p);
    s.apply(
        s.preview_import(&serde_json::to_string(&document).unwrap(), &room, "imports")
            .unwrap(),
    )
    .unwrap();
    let id = s.project().rooms[0].runs[0].cabinets[0].id.clone();
    let imported = s.project().cabinet(&id).unwrap().2.clone();
    assert_eq!(
        imported.plywood_context.len(),
        EffectiveConstruction::PLYWOOD_ROLES.len()
    );
    role(&mut s, &id, MaterialRole::Back, Some("oak"));
    assert_role(&s, &id, MaterialRole::Case, "birch-34");
    assert_role(&s, &id, MaterialRole::Back, "oak-14");
    role(&mut s, &id, MaterialRole::Back, None);
    assert_role(&s, &id, MaterialRole::Back, "maple-14");
    assert_role(&s, &id, MaterialRole::Case, "birch-34");
    replace(&mut s, &id, Some("walnut"));
    assert_unpinned(&s, &id);
    for role in EffectiveConstruction::PLYWOOD_ROLES {
        let view = s
            .project()
            .construction(s.project().cabinet(&id).unwrap().2)
            .unwrap();
        assert_eq!(view.family_id(role), Some("walnut"));
        assert_eq!(view.material_source(role), PlywoodSource::Cabinet);
    }
    assert_role(&s, &id, MaterialRole::Case, "walnut-34");
    assert_role(&s, &id, MaterialRole::Back, "walnut-14");
    let loaded = saved_roundtrip(&s);
    let mut s = Session::new(loaded);
    replace(&mut s, &id, None);
    assert_unpinned(&s, &id);
    assert_role(&s, &id, MaterialRole::Case, "maple-34");
    assert_role(&s, &id, MaterialRole::Back, "maple-14");
    assert_eq!(
        s.project().cabinet(&id).unwrap().2.profile_id,
        imported.profile_id
    );
    assert_eq!(
        s.project().cabinet(&id).unwrap().2.profile_override,
        imported.profile_override
    );
    let mut next = s.project().clone();
    next.plywood_defaults.as_mut().unwrap().general = Some("oak".into());
    s.apply(s.preview_project(next)).unwrap();
    assert_role(&s, &id, MaterialRole::Case, "oak-34");
}

#[test]
fn bookcase_root_controls_regenerated_modules_without_touching_support_or_profiles() {
    let f = fixture();
    let mut p = selected(&f.project, json!({"bookcase":{"general":"walnut"}}));
    let old_ids = modules(&p, &f.floor);
    let member = old_ids.iter().find(|id| *id != &f.floor).unwrap().clone();
    // Legacy portable pins on a member must not defeat a root selection/reset.
    p.cabinet_mut(&member)
        .unwrap()
        .plywood_context
        .insert(MaterialRole::Back, PlywoodChoice::FamilyId("oak".into()));
    let mut profile = p.profile(p.cabinet(&member).unwrap().2).unwrap().clone();
    profile.back_material = "mdf12".into(); // This component requires nominal 1/2, not root's 1/4.
    p.cabinet_mut(&member).unwrap().profile_override = Some(profile.clone());
    let mut s = Session::new(p);
    let base = s.project().cabinet("support").unwrap().2.clone();
    // Addressing a visible component still edits its logical bookcase root.
    role(&mut s, &member, MaterialRole::Back, Some("birch"));
    assert_eq!(
        s.project()
            .cabinet(&f.floor)
            .unwrap()
            .2
            .plywood_context
            .get(&MaterialRole::Back),
        Some(&PlywoodChoice::FamilyId("birch".into()))
    );
    assert_role(&s, &f.floor, MaterialRole::Case, "walnut-34");
    assert_role(&s, &f.floor, MaterialRole::Back, "birch-14");
    assert_role(&s, &member, MaterialRole::Back, "birch-12");
    source(&s, &member, MaterialRole::Back, PlywoodSource::Cabinet);
    assert_eq!(
        s.project().cabinet(&member).unwrap().2.profile_override,
        Some(profile.clone())
    );
    // Rejoin inheritance before regeneration too: obsolete oak must not reappear.
    role(&mut s, &member, MaterialRole::Back, None);
    assert_role(&s, &member, MaterialRole::Back, "walnut-12");
    role(&mut s, &f.floor, MaterialRole::Back, Some("birch"));
    let mut next = s.project().clone();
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
    s.apply(s.preview_project(next)).unwrap();
    let new_ids = modules(s.project(), &f.floor);
    assert!(new_ids.len() > old_ids.len());
    assert!(old_ids.iter().all(|id| new_ids.contains(id)));
    for id in &new_ids {
        assert_role(&s, id, MaterialRole::Case, "walnut-34");
        assert_role(
            &s,
            id,
            MaterialRole::Back,
            if id == &member {
                "birch-12"
            } else {
                "birch-14"
            },
        );
        if id != &f.floor {
            assert_unpinned(&s, id);
        }
    }
    assert_eq!(
        s.project().cabinet(&member).unwrap().2.profile_override,
        Some(profile)
    );
    role(&mut s, &f.floor, MaterialRole::Back, None);
    for id in &new_ids {
        assert_role(
            &s,
            id,
            MaterialRole::Back,
            if id == &member {
                "walnut-12"
            } else {
                "walnut-14"
            },
        );
        source(
            &s,
            id,
            MaterialRole::Back,
            PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
        );
    }
    let members_before: Vec<_> = new_ids
        .iter()
        .filter(|id| *id != &f.floor)
        .map(|id| s.project().cabinet(id).unwrap().2.clone())
        .collect();
    replace(&mut s, &member, Some("maple"));
    for old in &members_before {
        assert_eq!(
            s.project().cabinet(&old.id).unwrap().2,
            old,
            "general belongs only on root"
        );
    }
    for id in &new_ids {
        assert_role(&s, id, MaterialRole::Case, "maple-34");
        assert_role(
            &s,
            id,
            MaterialRole::Back,
            if id == &member {
                "maple-12"
            } else {
                "maple-14"
            },
        );
    }
    role(&mut s, &member, MaterialRole::Back, Some("oak"));
    // An older saved member may still carry pins. Root general wins, and whole
    // reset must remove these too rather than exposing obsolete selections.
    let mut legacy = s.project().clone();
    for material_role in [MaterialRole::Case, MaterialRole::Back] {
        legacy
            .cabinet_mut(&member)
            .unwrap()
            .plywood_context
            .insert(material_role, PlywoodChoice::FamilyId("oak".into()));
    }
    s.apply(s.preview_project(legacy)).unwrap();
    assert_role(&s, &member, MaterialRole::Case, "maple-34");
    replace(&mut s, &member, None);
    for id in &new_ids {
        assert_unpinned(&s, id);
        assert_role(&s, id, MaterialRole::Case, "walnut-34");
        assert_role(
            &s,
            id,
            MaterialRole::Back,
            if id == &member {
                "walnut-12"
            } else {
                "walnut-14"
            },
        );
    }
    replace(&mut s, &f.supported, Some("oak"));
    for id in modules(s.project(), &f.supported) {
        assert_role(&s, &id, MaterialRole::Case, "oak-34");
    }
    assert_eq!(s.project().cabinet("support").unwrap().2, &base);
    assert_role(&s, "support", MaterialRole::Case, "birch-34");
    assert_role(&s, "upper", MaterialRole::Case, "birch-34");
    saved_roundtrip(&s);
}

#[test]
fn preview_cancel_noop_undo_redo_and_reopen_preserve_physical_facts() {
    let f = fixture();
    let mut s = Session::new(f.project);
    let started = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "doors" && p.role == "case-side")
        .unwrap()
        .clone();
    s.record_part_quantities(&started.id, 1, 1).unwrap();
    let cuts = cutting::optimize(s.project(), s.design());
    let cost = estimate::estimate(s.project(), s.design(), &cuts);
    let buying = project_work::procurement(s.project(), s.design(), &cuts, &cost, &s.project().id);
    s.record_material(MaterialRecord {
        id: "receipt".into(),
        scope_id: s.project().id.clone(),
        basis: buying.rows[0].basis.clone(),
        available_quantity: 0.,
        ordered_quantity: 1.,
        received_quantity: 1.,
        source: "Test receipt".into(),
        recorded_revision: 0,
    })
    .unwrap();
    s.record_handoff().unwrap();
    let before = s.project().clone();
    let parts = s.design().parts.clone();
    let preview = s
        .preview_replace_cabinet_plywood("doors", Some("walnut"))
        .unwrap();
    assert!(preview.impacts().iter().any(|i| {
        i.part_id == started.id
            && i.before == started
            && i.after
                .as_ref()
                .is_some_and(|p| p.id == started.id && p.material_id == "walnut-34")
    }));
    assert_eq!(s.project(), &before);
    drop(preview);
    assert_eq!(s.project(), &before);
    assert_eq!(s.design().parts, parts);
    replace(&mut s, "doors", Some("walnut"));
    let accepted = s.project().clone();
    let changed_parts = s.design().parts.clone();
    replace(&mut s, "doors", Some("walnut"));
    assert_eq!(
        s.project(),
        &accepted,
        "no-op must not consume a revision or undo step"
    );
    assert_eq!(accepted.profiles, before.profiles);
    assert_eq!(accepted.progress, before.progress);
    assert_eq!(accepted.material_records, before.material_records);
    assert_eq!(accepted.workshop_handoff, before.workshop_handoff);
    for old in &parts {
        let new = changed_parts
            .iter()
            .find(|p| p.id == old.id)
            .expect("material-only edit retains physical IDs");
        assert_eq!(
            (new.quantity, new.finished_width, new.finished_length),
            (old.quantity, old.finished_width, old.finished_length)
        );
    }
    // Work recorded AFTER the design change must also survive design undo.
    let late_part = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "upper" && p.role == "case-side")
        .unwrap()
        .id
        .clone();
    s.record_part_quantities(&late_part, 1, 1).unwrap();
    let mut receipt = s.project().material_records[0].clone();
    receipt.ordered_quantity = 2.;
    receipt.received_quantity = 2.;
    s.record_material(receipt).unwrap();
    s.record_handoff().unwrap();
    let physical = s.project().clone();
    let loaded = saved_roundtrip(&s);
    assert!(s.undo());
    assert_eq!(s.project().progress, physical.progress);
    assert_eq!(s.project().material_records, physical.material_records);
    assert_eq!(s.project().workshop_handoff, physical.workshop_handoff);
    assert_eq!(s.project().rooms, before.rooms);
    assert_eq!(s.design().parts, parts);
    assert!(s.redo());
    assert_eq!(s.project().rooms, accepted.rooms);
    assert_eq!(s.design().parts, changed_parts);
    assert_eq!(s.project().progress, physical.progress);
    assert_eq!(s.project().material_records, physical.material_records);
    assert_eq!(s.project().workshop_handoff, physical.workshop_handoff);
    let mut reopened = Session::new(loaded);
    let mut next = reopened.project().clone();
    next.plywood_defaults.as_mut().unwrap().general = Some("oak".into());
    reopened.apply(reopened.preview_project(next)).unwrap();
    assert_role(&reopened, "doors", MaterialRole::Case, "walnut-34");
    assert_role(&reopened, "drawers", MaterialRole::Case, "oak-34");
    replace(&mut reopened, "doors", None);
    assert_eq!(
        reopened.project().cabinet("doors").unwrap().2,
        before.cabinet("doors").unwrap().2
    );
    assert_role(&reopened, "doors", MaterialRole::Case, "oak-34");
}

#[test]
fn explicit_plinth_uses_owner_general_with_its_own_nominal_profile_and_identity() {
    let f = fixture();
    let mut p = f.project;
    layout::materialize_platforms(&mut p);
    let mut profile = p.profiles[0].clone();
    profile.case_material = "mdf12".into();
    profile.edge_allowance = l("1/8");
    let span = p.rooms[0].runs[0]
        .platform_spans
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|span| span.members == ["doors"])
        .unwrap();
    span.platform.height = l("5");
    span.platform.setback = l("3");
    span.profile_override = Some(profile);
    let mut s = Session::new(p);
    let before = s.project().clone();
    let plinth = |s: &Session| {
        s.design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == "doors" && p.role == "platform")
            .cloned()
            .collect::<Vec<_>>()
    };
    let original = plinth(&s);
    assert!(!original.is_empty());
    replace(&mut s, "doors", Some("walnut"));
    assert_role(&s, "doors", MaterialRole::Case, "walnut-34");
    let changed = plinth(&s);
    assert_eq!(changed.len(), original.len());
    for part in &changed {
        assert_eq!(part.material_id, "walnut-12");
        assert_eq!(part.thickness, l("1/2"));
        assert_eq!(part.finished_width, l("5"));
        assert_eq!(part.width, l("5 1/4")); // 5 + two 1/8 machining allowances.
        assert!(original.iter().any(|old| old.id == part.id));
    }
    // 24 depth - 3 setback - two 1/2-thick longitudinal rails.
    assert_eq!(
        changed
            .iter()
            .find(|p| p.name.contains("cross"))
            .unwrap()
            .finished_length,
        l("20")
    );
    assert_eq!(
        s.project().rooms[0].runs[0].platform_spans,
        before.rooms[0].runs[0].platform_spans
    );
    assert_eq!(s.project().profiles, before.profiles);
    let loaded = saved_roundtrip(&s);
    let mut reopened = Session::new(loaded);
    assert_eq!(plinth(&reopened), changed);
    replace(&mut reopened, "doors", None);
    assert!(
        plinth(&reopened)
            .iter()
            .all(|p| p.material_id == "birch-12")
    );
    assert_eq!(
        reopened.project().rooms[0].runs[0].platform_spans,
        before.rooms[0].runs[0].platform_spans
    );
}
