use sawdraft::{
    defaults::legacy_project as empty_project, engine::calculate, measure::Length, model::*,
};
fn fixture(kind: CabinetKind) -> Project {
    let mut p = empty_project();
    let mut run = Run::new("Test run", RunKind::Wall);
    run.fitting_allowance = Length::ZERO;
    run.cabinets.push(Cabinet::preset(kind, "Test cabinet"));
    p.rooms[0].runs.push(run);
    p
}
fn part<'a>(d: &'a Design, role: &str) -> &'a Part {
    d.parts.iter().find(|p| p.role == role).unwrap()
}
#[test]
fn selected_blum_profile_resolves_reference_discrepancy_and_coordinates() {
    let p = fixture(CabinetKind::Base);
    let d = calculate(&p);
    let o = &d.openings[0];
    assert_eq!(o.width, l("33"));
    assert_eq!(o.drawer_inside_width, Some(Length::inch(3981, 127)));
    assert_eq!(o.drawer_outside_width, Some(Length::inch(16559, 508)));
    let end = part(&d, "drawer-box-end");
    assert_eq!(end.finished_width, Length::inch(3981, 127));
    assert_eq!(part(&d, "drawer-side").finished_length, Length::mm(533, 1));
    assert_eq!(d.assemblies[0].carcass_height, l("30 1/2"));
    assert_eq!(d.assemblies[0].elevation, l("4"));
    assert_eq!(part(&d, "case-side").finished_width, l("23 1/4"));
    assert_eq!(part(&d, "case-bottom").finished_width, l("35 1/2"));
    assert!(part(&d, "case-bottom").ready);
    assert!(d.parts.iter().any(|p| {
        p.machining.iter().any(|m| {
            m.kind == "bore" && m.width == Length::mm(6, 1) && m.depth == Length::mm(10, 1)
        })
    }));
    assert_eq!(
        d.hardware
            .iter()
            .filter(|h| h.hardware_id == "blum-563h5330b-v15")
            .map(|h| h.quantity)
            .sum::<u32>(),
        3
    );
}
#[test]
fn editing_front_height_and_stock_updates_the_same_assembly() {
    let mut p = fixture(CabinetKind::Base);
    p.rooms[0].runs[0].cabinets[0].sections[0].fronts[0].height = Some(l("8"));
    let before = calculate(&p);
    assert_eq!(before.openings[0].height, l("7"));
    assert_eq!(before.openings[1].height, l("8 3/4"));
    let end_id = part(&before, "drawer-box-end").id.clone();
    p.materials
        .iter_mut()
        .find(|m| m.id == "drawer58")
        .unwrap()
        .thickness = l("1/2");
    let after = calculate(&p);
    assert_eq!(
        after.openings[0].drawer_inside_width,
        before.openings[0].drawer_inside_width
    );
    assert_eq!(
        after.openings[0].drawer_outside_width,
        Some(Length::inch(4108, 127))
    );
    assert_eq!(part(&after, "drawer-box-end").id, end_id);
    assert_eq!(part(&after, "drawer-box-end").thickness, l("1/2"));
}
#[test]
fn missing_hardware_stays_local_and_does_not_freeze_an_unrelated_cabinet() {
    let mut p = fixture(CabinetKind::Base);
    let mut other = Cabinet::preset(CabinetKind::Base, "Other");
    other.offset = l("36");
    let good = other.id.clone();
    p.rooms[0].runs[0].cabinets.push(other);
    let bad = p.rooms[0].runs[0].cabinets[0].id.clone();
    p.rooms[0].runs[0].cabinets[0].slide_id = "unknown".into();
    let d = calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.entity_id == bad && i.severity == Severity::Provisional)
    );
    assert_eq!(
        d.parts
            .iter()
            .filter(|x| x.cabinet_id == bad && x.role == "drawer-side")
            .count(),
        0
    );
    assert_eq!(
        d.parts
            .iter()
            .filter(|x| x.cabinet_id == good && x.role == "drawer-side" && x.ready)
            .count(),
        6
    );
}
#[test]
fn shelves_reach_actual_case_walls_and_shared_platform_breaks_at_gaps() {
    let mut p = fixture(CabinetKind::Base);
    let c = &mut p.rooms[0].runs[0].cabinets[0];
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    c.sections[0].shelves.push(Shelf {
        id: "fixed".into(),
        kind: ShelfKind::Fixed,
        elevation: l("15"),
        depth: l("20"),
    });
    let mut other = Cabinet::preset(CabinetKind::Base, "After gap");
    other.offset = l("40");
    p.rooms[0].runs[0].cabinets.push(other);
    let d = calculate(&p);
    let shelf = part(&d, "shelf");
    assert_eq!(shelf.finished_width, l("34 1/2"));
    assert_eq!(shelf.origin[0], l("3/4"));
    assert_eq!(
        d.parts
            .iter()
            .filter(|p| p.role == "platform" && p.name.contains("rear rail"))
            .count(),
        2
    );
}
#[test]
fn sink_width_alone_is_provisional_and_scene_obstacles_block_only_interference() {
    let mut p = fixture(CabinetKind::Sink);
    let d = calculate(&p);
    assert!(
        d.issues
            .iter()
            .any(|i| i.field == "sinks" && i.severity == Severity::Provisional)
    );
    assert!(
        d.parts
            .iter()
            .filter(|p| p.role != "platform")
            .all(|p| !p.ready)
    );
    p.rooms[0].obstacles.push(Obstacle {
        wall_face: None,
        id: "appliance".into(),
        name: "Range".into(),
        kind: ObstacleKind::Appliance,
        x: l("12"),
        y: l("12"),
        width: l("30"),
        depth: l("24"),
        z: l("0"),
        height: l("36"),
        clearance: l("0"),
    });
    assert!(
        calculate(&p)
            .issues
            .iter()
            .any(|i| i.field == "obstacles" && i.severity == Severity::Error)
    );
}
#[test]
fn upper_height_and_closed_box_are_separate_from_platform() {
    let mut p = fixture(CabinetKind::Upper);
    let available = p.rooms[0].runs[0].upper_height(p.rooms[0].ceiling);
    assert_eq!(available, l("54"));
    p.rooms[0].runs[0].cabinets[0].height = available;
    let d = calculate(&p);
    assert_eq!(d.assemblies[0].carcass_height, l("54"));
    assert_eq!(d.assemblies[0].elevation, l("54"));
    assert_eq!(d.parts.iter().filter(|p| p.role == "case-top").count(), 1);
    assert!(!d.parts.iter().any(|p| p.role == "platform"));
}

#[test]
fn assembly_reference_only_includes_the_cabinets_actual_work() {
    let drawers = calculate(&fixture(CabinetKind::Base));
    let steps = drawers.assemblies[0].steps.join(" ");
    assert!(steps.contains("drawer bottoms/hooks"));
    assert!(!steps.contains("hinges"));
    assert!(steps.contains("independent kick plate"));
    assert!(
        !drawers.assemblies[0].steps[0].starts_with("1."),
        "Presentation supplies numbering once"
    );
    let upper = calculate(&fixture(CabinetKind::Upper));
    let steps = upper.assemblies[0].steps.join(" ");
    assert!(steps.contains("hinges"));
    assert!(!steps.contains("drawer bottoms/hooks"));
    assert!(!steps.contains("kick plate"));
    assert!(steps.contains("mounting supports"));
    let mut no_base = fixture(CabinetKind::Base);
    no_base.rooms[0].runs[0].platform.enabled = false;
    assert!(
        !calculate(&no_base).assemblies[0]
            .steps
            .join(" ")
            .contains("kick plate")
    );
}

#[test]
fn mixed_front_instructions_keep_the_same_stages_as_their_physical_parts() {
    let mut p = fixture(CabinetKind::Base);
    p.rooms[0].runs[0].cabinets[0].sections[0].fronts = vec![
        Front::new(FrontKind::Drawer),
        Front::new(FrontKind::DoorPair),
    ];
    let d = calculate(&p);
    let assembly = &d.assemblies[0];
    assert!(assembly.steps[4].contains("Drawer boxes"));
    assert!(assembly.steps[5].contains("Fronts") && assembly.steps[5].contains("hinges"));
    for part in &d.parts {
        assert!((part.assembly_step as usize) <= assembly.steps.len());
        if part.assembly_step == 6 {
            assert!(assembly.steps[part.assembly_step as usize - 1].contains("Fronts"));
        }
    }
}
