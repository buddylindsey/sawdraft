use sawdraft::{
    application::Session,
    bookcase,
    construction::{ConstructionOwner, MaterialRole},
    defaults, full_height, layout,
    measure::Length,
    model::*,
};

fn fixture() -> Project {
    let mut project = defaults::legacy_project();
    project.rooms[0].ceiling = Length::whole(108);
    let mut run = Run::new("Wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = Length::whole(180);
    run.fitting_allowance = Length::ZERO;
    project.rooms[0].runs = vec![run];
    project
}

#[test]
fn borrowed_view_preserves_profile_precedence_and_missing_references() {
    let project = fixture();
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Detached candidate");
    let original = project.clone();
    let view = project.construction(&cabinet).unwrap();
    assert!(std::ptr::eq(view.profile(), &project.profiles[0]));
    assert!(std::ptr::eq(view.owner().root(), &cabinet));
    assert_eq!(view.material_id(MaterialRole::Case), "ply34");
    assert_eq!(
        view.material(MaterialRole::Case).unwrap().thickness,
        Length::inch(3, 4)
    );

    let mut override_profile = project.profiles[0].clone();
    override_profile.case_material = "missing-case".into();
    override_profile.back_material = "ply34".into();
    cabinet.profile_id = "missing-profile".into();
    cabinet.profile_override = Some(override_profile);
    let before = cabinet.clone();
    let view = project.construction(&cabinet).unwrap();
    assert!(std::ptr::eq(
        view.profile(),
        cabinet.profile_override.as_ref().unwrap()
    ));
    assert_eq!(view.material_id(MaterialRole::Case), "missing-case");
    assert!(view.material(MaterialRole::Case).is_none());
    assert_eq!(
        view.material(MaterialRole::Back).unwrap().thickness,
        Length::inch(3, 4)
    );
    assert_eq!(cabinet, before);
    cabinet.profile_override = None;
    assert!(project.construction(&cabinet).is_none());
    assert_eq!(project, original);
}

#[test]
fn bookcase_modules_share_owner_but_keep_component_profiles_and_separate_base() {
    let mut project = fixture();
    let mut base = Cabinet::preset(CabinetKind::Base, "Support");
    base.id = "base".into();
    base.width = Length::whole(36);
    project.rooms[0].runs[0].cabinets.push(base);
    let (mut project, root_id) = bookcase::add(
        &project,
        "wall",
        0,
        Length::ZERO,
        Length::whole(36),
        Some("base"),
    )
    .unwrap();
    project.cutting.max_panel_length = Length::whole(40);
    let mut session = Session::new(project);
    let project = bookcase::split(session.project(), &root_id).unwrap();
    let preview = session.preview_project(project);
    session.apply(preview).unwrap();
    let (_, _, group, _) = bookcase::group(session.project(), &root_id).unwrap();
    let members = group.columns[0].modules.clone();
    assert!(members.len() > 1);
    let mut next = session.project().clone();
    let mut profile = next.profiles[0].clone();
    profile.case_material = "ply14".into();
    next.cabinet_mut(&members[1]).unwrap().profile_override = Some(profile);
    // The borrowed view also supports candidates before preparation.
    let before = next.clone();
    for (index, id) in members.iter().enumerate() {
        let c = next.cabinet(id).unwrap().2;
        let view = next.construction(c).unwrap();
        assert!(matches!(view.owner(), ConstructionOwner::Bookcase { .. }));
        assert_eq!(view.owner().root().id, root_id);
        assert_eq!(
            view.material_id(MaterialRole::Case),
            if index == 1 { "ply14" } else { "ply34" }
        );
    }
    let base = next.cabinet("base").unwrap().2;
    let view = next.construction(base).unwrap();
    assert!(matches!(view.owner(), ConstructionOwner::Cabinet(_)));
    assert_eq!(view.owner().root().id, "base");
    assert_eq!(next, before);
}

#[test]
fn full_height_owner_is_root_without_overriding_upper_profile_fallback() {
    let project = fixture();
    let gap = layout::gaps(&project, "wall", 0, Length::ZERO, Length::whole(35))[0].clone();
    let (mut project, root_id) =
        full_height::add(&project, &gap, &full_height::Options::default()).unwrap();
    let mut root_profile = project.profiles[0].clone();
    root_profile.id = "root-only-profile".into();
    project.cabinet_mut(&root_id).unwrap().profile_override = Some(root_profile);
    let session = Session::new(project);
    let project = session.project();
    let before = project.clone();
    let (_, _, group, _) = full_height::group(project, &root_id).unwrap();
    for id in &group.columns[0].modules {
        let c = project.cabinet(id).unwrap().2;
        let view = project.construction(c).unwrap();
        assert!(matches!(view.owner(), ConstructionOwner::FullHeight { .. }));
        assert_eq!(view.owner().root().id, root_id);
        assert!(std::ptr::eq(view.profile(), project.profile(c).unwrap()));
    }
    assert_eq!(project, &before);
}
