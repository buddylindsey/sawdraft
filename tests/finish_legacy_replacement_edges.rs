use sawdraft::{
    application::{FinishCoverageFace as Face, Session},
    defaults,
    measure::Length,
    model::*,
};

fn fixture() -> Project {
    let mut project = defaults::legacy_project();
    let mut run = Run::new("Replacement edges", RunKind::Wall);
    run.length = Length::inch(180, 1);
    run.platform.enabled = false;
    let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Cabinet");
    cabinet.id = "a".into();
    cabinet.offset = Length::inch(30, 1);
    cabinet.surfaces.left = Surface::DecorativePanel;
    cabinet.finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    });
    run.cabinets.push(cabinet);
    project.rooms[0].runs = vec![run];
    project.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: Length::inch(1, 8),
    });
    project
}

#[test]
fn invalid_or_disabled_replacement_cannot_discard_a_treatment() {
    let session = Session::new(fixture());
    let before = session.project().clone();
    let parts = session.design().parts.clone();
    for (id, faces) in [
        ("a", vec![]),
        ("missing", vec![Face::Left]),
        ("a", vec![Face::Left, Face::Front]),
    ] {
        assert!(
            session
                .preview_cabinet_finish_replacement(id, &faces)
                .is_err()
        );
        assert_eq!(session.project(), &before);
        assert_eq!(session.design().parts, parts);
    }
    for local_disable in [false, true] {
        let mut project = fixture();
        if local_disable {
            project
                .cabinet_mut("a")
                .unwrap()
                .finish_panels
                .as_mut()
                .unwrap()
                .enabled = Some(false);
        } else {
            project.finish_panels = None;
        }
        let session = Session::new(project);
        let before = session.project().clone();
        assert!(
            session
                .preview_cabinet_finish_replacement("a", &[Face::Left])
                .is_err()
        );
        assert_eq!(session.project(), &before);
    }
}

#[test]
fn repeated_faces_produce_the_same_review_and_one_covering() {
    let mut project = fixture();
    // Portable local enablement is effective even without enabled project settings.
    project.finish_panels.as_mut().unwrap().enabled = false;
    project
        .cabinet_mut("a")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .enabled = Some(true);
    let session = Session::new(project);
    let once = session
        .preview_cabinet_finish_replacement("a", &[Face::Left])
        .unwrap();
    let repeated = session
        .preview_cabinet_finish_replacement("a", &[Face::Left, Face::Left])
        .unwrap();
    assert_eq!(once.project(), repeated.project());
    assert_eq!(once.design().parts, repeated.design().parts);
    assert_eq!(once.summary(), repeated.summary());
    assert_eq!(
        repeated
            .design()
            .parts
            .iter()
            .filter(|p| p.id == "a/finish-left")
            .count(),
        1
    );
}
