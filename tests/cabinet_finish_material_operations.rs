//! Logical finish material edits use the same Session boundary as the GUI.
#[path = "support/type_plywood.rs"]
mod support;

use sawdraft::{
    application::Session,
    construction::{MaterialRole, PlywoodSource},
    measure::Length,
    model::*,
};
use support::*;

#[test]
fn member_selected_finish_set_and_reset_preserve_all_other_intent() {
    let f = fixture();
    let mut p = f.project;
    p.finish_panels = Some(FinishPanelSettings {
        material: PlywoodChoice::FamilyId("walnut".into()),
        enabled: false,
        trim_allowance: l("1/8"),
    });
    let root = f.floor;
    let members = modules(&p, &root);
    let selected = members.iter().find(|id| *id != &root).unwrap();
    for (i, id) in members.iter().enumerate() {
        p.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
            material: Some(PlywoodChoice::MaterialId("oak-14".into())),
            faces: FinishPanelFaces {
                left: FinishFaceMode::Auto,
                right: FinishFaceMode::Cover,
                back: FinishFaceMode::LeaveUncovered,
            },
            base_faces: FinishBaseFaces {
                front: FinishFaceMode::Cover,
                left: FinishFaceMode::LeaveUncovered,
                right: FinishFaceMode::Auto,
                back: FinishFaceMode::Cover,
            },
            enabled: Some(i == 0),
            trim_allowance: Some(if i == 0 { l("3/16") } else { Length::mm(7, 3) }),
        });
    }
    // A supporting base has its own construction owner, even when the bookcase
    // above it is selected. Exercise that owner as well as a multi-box owner.
    p.cabinet_mut("support").unwrap().finish_panels =
        p.cabinet(&root).unwrap().2.finish_panels.clone();
    let mut session = Session::new(p);
    for selected in [selected, &f.supported] {
        let before = session.project().clone();
        let owner = before
            .construction(before.cabinet(selected).unwrap().2)
            .unwrap()
            .owner()
            .root()
            .id
            .clone();
        for (choice, family, source) in [
            (
                Some(PlywoodChoice::FamilyId("maple".into())),
                "maple",
                PlywoodSource::Cabinet,
            ),
            (None, "walnut", PlywoodSource::Project),
        ] {
            let accepted = session.project().clone();
            let preview = session
                .preview_cabinet_finish_material(selected, choice.clone())
                .unwrap();
            assert_eq!(session.project(), &accepted, "preview must be read-only");
            assert!(
                preview.blocking_errors().is_empty(),
                "{:?}",
                preview.blocking_errors()
            );
            session.apply(preview).unwrap();
            let after = session.project();
            assert_eq!(after.finish_panels, before.finish_panels);
            assert_eq!(after.plywood_defaults, before.plywood_defaults);
            assert_eq!(after.profiles, before.profiles);
            for cabinet in accepted
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.cabinets)
            {
                let mut expected = cabinet.clone();
                let same_owner = before.construction(cabinet).unwrap().owner().root().id == owner;
                if same_owner {
                    if let Some(settings) = expected.finish_panels.as_mut() {
                        settings.material = None;
                    }
                    if expected.id == owner && choice.is_some() {
                        expected
                            .finish_panels
                            .get_or_insert_with(Default::default)
                            .material = choice.clone();
                    }
                }
                let actual = after.cabinet(&cabinet.id).unwrap().2;
                assert_eq!(
                    actual, &expected,
                    "only material changes for {}",
                    cabinet.id
                );
                if same_owner {
                    let view = after.construction(actual).unwrap();
                    assert_eq!(view.family_id(MaterialRole::Finish), Some(family));
                    assert_eq!(view.material_source(MaterialRole::Finish), source);
                }
            }
        }
    }
}

#[test]
fn finish_reset_without_settings_stays_sparse_and_missing_target_is_rejected() {
    let f = fixture();
    let session = Session::new(f.project);
    let before = session.project();
    let preview = session
        .preview_cabinet_finish_material(&f.floor, None)
        .unwrap();
    for id in modules(before, &f.floor) {
        assert!(
            preview
                .project()
                .cabinet(&id)
                .unwrap()
                .2
                .finish_panels
                .is_none()
        );
    }
    assert!(
        session
            .preview_cabinet_finish_material("missing", None)
            .is_err()
    );
    assert!(!session.dirty);
}
