use sawdraft::{application::Session, defaults, measure::Length, model::*};

fn n(value: &str) -> Length {
    value.parse().unwrap()
}

#[test]
fn run_fillers_contact_installed_sides_without_gaps_or_overlaps() {
    // Independently worked outward growth: max(0, actual skin - case inset).
    // Legacy applied panels remain outside the nominal frame regardless of inset.
    for (inset_left, inset_right, thickness, covered, legacy, left, right) in [
        ("0", "0", "1/4", true, false, "1/4", "1/4"),
        ("1/4", "1/4", "1/4", true, false, "0", "0"),
        ("1/8", "3/8", "3/16", true, false, "1/16", "0"),
        ("0", "0", "1/4", false, false, "0", "0"),
        ("1/4", "1/4", "1/4", false, true, "1/4", "1/4"),
    ] {
        let mut project = defaults::legacy_project();
        project.rooms[0].width = n("240");
        project.rooms[0].obstacles.clear();
        project.profiles[0].case_inset_left = n(inset_left);
        project.profiles[0].case_inset_right = n(inset_right);
        let material = project
            .materials
            .iter_mut()
            .find(|m| m.id == "ply14")
            .unwrap();
        material.thickness = n(thickness);
        material.rough_thickness = n(thickness);
        let mut run = Run::new("Fitted fillers", RunKind::Wall);
        run.length = n("2") + n(left) + n("30") + n(right) + n("3");
        run.filler_left = n("2");
        run.filler_right = n("3");
        run.fitting_allowance = Length::ZERO;
        run.platform.enabled = false;
        let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Covered end cabinet");
        cabinet.id = "a".into();
        cabinet.offset = n("2") + n(left);
        cabinet.width = n("30");
        cabinet.height = n("30");
        cabinet.depth = n("24 3/4");
        cabinet.mount_height = n("54");
        cabinet.mounting_fasteners = Some(4);
        if legacy {
            cabinet.surfaces.left = Surface::PlainPanel;
            cabinet.surfaces.right = Surface::DecorativePanel;
            cabinet.surfaces.panel_material = Some("ply14".into());
        }
        run.cabinets = vec![cabinet];
        project.rooms[0].runs = vec![run];
        let mut session = Session::new(project);
        let mut next = session.project().clone();
        next.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
            enabled: Some(true),
            material: Some(PlywoodChoice::MaterialId("ply14".into())),
            faces: FinishPanelFaces {
                left: if covered {
                    FinishFaceMode::Cover
                } else {
                    FinishFaceMode::LeaveUncovered
                },
                right: if covered {
                    FinishFaceMode::Cover
                } else {
                    FinishFaceMode::LeaveUncovered
                },
                back: FinishFaceMode::LeaveUncovered,
            },
            ..Default::default()
        });
        let preview = session.preview_project(next);
        assert!(
            preview.blocking_errors().is_empty(),
            "{:?}",
            preview.blocking_errors()
        );
        session.apply(preview).unwrap();
        let report = session.report_source();
        let part = |id: &str| report.design().parts.iter().find(|p| p.id == id).unwrap();
        let offset = report.project().cabinet("a").unwrap().2.offset;
        assert_eq!(offset, n("2") + n(left));
        assert_eq!(report.project().cabinet("a").unwrap().2.width, n("30"));
        let lf = part("a/filler-left");
        let rf = part("a/filler-right");
        assert!(lf.ready && rf.ready);
        assert_eq!(lf.axes, [Axis::X, Axis::Z]);
        assert_eq!(rf.axes, [Axis::X, Axis::Z]);
        assert_eq!(lf.finished_width, n("2"));
        assert_eq!(rf.finished_width, n("3"));
        // Fillers occupy exactly [0,2] and [32+EL+ER,35+EL+ER].
        assert_eq!(offset + lf.origin[0], Length::ZERO);
        assert_eq!(
            offset + rf.origin[0] + rf.finished_width,
            report.project().rooms[0].runs[0].length
        );
        if !legacy {
            let ls = part("a/frame-left");
            let rs = part("a/frame-right");
            assert_eq!(lf.origin[0] + lf.finished_width, ls.origin[0]);
            assert_eq!(rf.origin[0], rs.origin[0] + rs.finished_width);
            // Same Y/Z volumes: exact X contact above excludes positive overlap.
            for (filler, stile) in [(lf, ls), (rf, rs)] {
                assert_eq!(filler.origin[1..], stile.origin[1..]);
                assert_eq!(filler.thickness, stile.thickness);
                assert_eq!(filler.finished_length, stile.finished_length);
            }
        } else {
            assert_eq!(lf.origin[0] + lf.finished_width, -n(thickness));
            assert_eq!(rf.origin[0], n("30") + n(thickness));
        }
    }
}
