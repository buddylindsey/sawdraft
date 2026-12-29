use sawdraft::{application::Session, defaults, measure::Length, model::*, persistence};

fn n(value: &str) -> Length {
    value.parse().unwrap()
}

#[test]
fn import_positions_new_finished_assembly_without_moving_existing_cabinets() {
    for (run_length, fits) in [("100", true), ("60 3/4", false)] {
        let mut project = defaults::legacy_project();
        project.rooms[0].width = n("240");
        project.rooms[0].obstacles.clear();
        let mut run = Run::new("Finished imports", RunKind::Wall);
        run.length = n(run_length);
        run.fitting_allowance = Length::ZERO;
        run.platform.enabled = false;
        let run_id = run.id.clone();
        let room_id = project.rooms[0].id.clone();
        let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Finished cabinet");
        cabinet.id = "existing".into();
        cabinet.width = n("30");
        cabinet.height = n("30");
        cabinet.depth = n("24 3/4");
        cabinet.offset = n("1/4");
        cabinet.mount_height = n("54");
        cabinet.mounting_fasteners = Some(4);
        cabinet.finish_panels = Some(CabinetFinishPanels {
            enabled: Some(true),
            material: Some(PlywoodChoice::MaterialId("ply14".into())),
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::Cover,
                // Keep this explicit side-panel count independent of Auto backs.
                back: FinishFaceMode::LeaveUncovered,
            },
            ..Default::default()
        });
        run.cabinets.push(cabinet);
        project.rooms[0].runs = vec![run];
        let mut session = Session::new(project);
        let before = session.project().clone();
        let doc = persistence::cabinet_document(&before, "existing").unwrap();
        let preview = session
            .preview_import(&serde_json::to_string(&doc).unwrap(), &room_id, &run_id)
            .unwrap();
        let imported = preview.project().rooms[0].runs[0].cabinets.last().unwrap();
        // Existing finished interval [0,30 1/2]; new left skin adds 1/4
        // before its nominal frame. The new finished right edge is 61.
        assert_eq!(imported.offset, n("30 3/4"));
        assert_eq!(imported.width, n("30"));
        assert_eq!(
            preview.project().cabinet("existing").unwrap().2,
            before.cabinet("existing").unwrap().2
        );
        assert_eq!(session.validate_change(&preview).is_ok(), fits);
        assert_eq!(session.apply(preview).is_ok(), fits);
        if fits {
            assert_eq!(
                session
                    .design()
                    .parts
                    .iter()
                    .filter(|part| part.role == "finish-panel")
                    .count(),
                4
            );
        } else {
            assert_eq!(session.project(), &before);
        }
    }
}
